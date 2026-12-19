//! Bounded interpreter for Diamond settings modules. On import and settings changes, guest
//! pointers address a private data page, never a host pointer or a game object.
use wasmparser::{DataKind, ExternalKind, Operator, Parser, Payload, TypeRef, Validator};

#[derive(Default)]
struct Settings<'a> {
    imports: Vec<&'a str>,
    globals: Vec<i32>,
    functions: Vec<Vec<Operator<'a>>>,
    page: &'a [u8],
    keys: Vec<&'a str>,
    flags: Option<[i32; 4]>,
    fuel: usize,
}

impl<'a> Settings<'a> {
    fn text(&self, start: i32, len: i32) -> Option<&'a str> {
        let start = usize::try_from(start).ok()?;
        if !(1..=256).contains(&len) {
            return None;
        }
        std::str::from_utf8(self.page.get(start..start.checked_add(len as usize)?)?).ok()
    }

    fn run(&mut self, index: usize, arg: Option<i32>, depth: usize) -> Option<()> {
        if depth > 4 {
            return None;
        }
        let index = index.checked_sub(self.imports.len())?;
        let mut stack = Vec::<i32>::new();
        let mut active = true;
        let mut blocks = Vec::new();
        let mut pc = 0;
        loop {
            self.fuel = self.fuel.checked_sub(1)?;
            let op = self.functions.get(index)?.get(pc)?.clone();
            pc += 1;
            if stack.len() > 32 || blocks.len() > 8 {
                return None;
            }
            match op {
                Operator::If {
                    blockty: wasmparser::BlockType::Empty,
                } => {
                    blocks.push(active);
                    active = active && stack.pop()? != 0;
                }
                Operator::Else => active = *blocks.last()? && !active,
                Operator::End => match blocks.pop() {
                    Some(parent) => active = parent,
                    None => return stack.is_empty().then_some(()),
                },
                _ if !active => {}
                Operator::I32Const { value } => stack.push(value),
                Operator::LocalGet { local_index: 0 } => stack.push(arg?),
                Operator::GlobalGet { global_index } => {
                    stack.push(*self.globals.get(global_index as usize)?)
                }
                Operator::GlobalSet { global_index } => {
                    *self.globals.get_mut(global_index as usize)? = stack.pop()?
                }
                Operator::I32Eqz => {
                    let a = stack.pop()?;
                    stack.push(i32::from(a == 0));
                }
                Operator::I32Eq => {
                    let (b, a) = (stack.pop()?, stack.pop()?);
                    stack.push(i32::from(a == b));
                }
                Operator::Call { function_index } => {
                    let f = function_index as usize;
                    match self.imports.get(f).copied() {
                        None => self.run(f, None, depth + 1)?,
                        Some("register_setting_button") => {
                            let (len, ptr, n, key) =
                                (stack.pop()?, stack.pop()?, stack.pop()?, stack.pop()?);
                            self.text(ptr, len)?;
                            let name = self.text(key, n)?;
                            if self.keys.len() >= 32 || self.keys.contains(&name) {
                                return None;
                            }
                            self.keys.push(name);
                            stack.push(self.keys.len() as i32);
                        }
                        Some("update_setting_button") => {
                            let (len, ptr, id) = (stack.pop()?, stack.pop()?, stack.pop()?);
                            self.text(ptr, len)?;
                            self.keys.get(usize::try_from(id).ok()?.checked_sub(1)?)?;
                        }
                        Some("set_mouse_tweaks_config") => {
                            let mut flags = [0; 4];
                            for flag in flags.iter_mut().rev() {
                                *flag = stack.pop()?;
                                if !matches!(*flag, 0 | 1) {
                                    return None;
                                }
                            }
                            self.flags = Some(flags);
                        }
                        _ => return None,
                    }
                }
                _ => return None,
            }
        }
    }
}

/// Probe initialization and both transitions of each switch. Only bind an
/// implementation whose calls agree with the declared host contract.
pub fn mouse_profile(bytes: &[u8], keys: &[&str; 8], defaults: u8) -> Option<()> {
    run_profile(bytes, keys, defaults, None).map(|_| ())
}

/// Restore settings by sending the module its registered button IDs. The four
/// game-facing flags come from the guest, not the order of the manifest rows.
pub fn mouse_settings(bytes: &[u8], keys: &[&str; 8], defaults: u8, requested: u8) -> Option<u8> {
    run_profile(bytes, keys, defaults, Some(requested))
}

fn run_profile(bytes: &[u8], keys: &[&str; 8], defaults: u8, requested: Option<u8>) -> Option<u8> {
    if bytes.len() > 65536 || !bytes.starts_with(b"\0asm\x01\0\0\0") {
        return None;
    }
    Validator::new().validate_all(bytes).ok()?;
    let mut vm = Settings {
        fuel: 16384,
        ..Default::default()
    };
    let (mut init, mut click) = (None, None);
    for section in Parser::new(0).parse_all(bytes) {
        match section.ok()? {
            Payload::ImportSection(entries) => {
                for item in entries.into_imports() {
                    let item = item.ok()?;
                    if item.module != "diamond"
                        || !matches!(item.ty, TypeRef::Func(_))
                        || !matches!(
                            item.name,
                            "register_setting_button"
                                | "update_setting_button"
                                | "set_mouse_tweaks_config"
                        )
                    {
                        return None;
                    }
                    vm.imports.push(item.name);
                }
            }
            Payload::GlobalSection(entries) => {
                for item in entries {
                    let item = item.ok()?;
                    let mut reader = item.init_expr.get_operators_reader();
                    let Operator::I32Const { value } = reader.read().ok()? else {
                        return None;
                    };
                    if vm.globals.len() >= 64 || !matches!(reader.read().ok()?, Operator::End) {
                        return None;
                    }
                    vm.globals.push(value);
                }
            }
            Payload::ExportSection(entries) => {
                for item in entries {
                    let item = item.ok()?;
                    if item.kind == ExternalKind::Func {
                        match item.name {
                            "dmod_init" => init = Some(item.index as usize),
                            "dmod_on_setting_button" => click = Some(item.index as usize),
                            _ => {}
                        }
                    }
                }
            }
            Payload::CodeSectionEntry(body) => {
                let mut reader = body.get_operators_reader().ok()?;
                let mut ops = Vec::new();
                while !reader.eof() {
                    if ops.len() >= 1024 {
                        return None;
                    }
                    ops.push(reader.read().ok()?);
                }
                if vm.functions.len() >= 32 {
                    return None;
                }
                vm.functions.push(ops);
            }
            Payload::DataSection(entries) => {
                for item in entries {
                    let item = item.ok()?;
                    let DataKind::Active {
                        memory_index: 0,
                        offset_expr,
                    } = item.kind
                    else {
                        return None;
                    };
                    let mut reader = offset_expr.get_operators_reader();
                    if !vm.page.is_empty()
                        || !matches!(reader.read().ok()?, Operator::I32Const { value: 0 })
                        || !matches!(reader.read().ok()?, Operator::End)
                    {
                        return None;
                    }
                    vm.page = item.data;
                }
            }
            Payload::StartSection { .. } => return None,
            _ => {}
        }
    }
    vm.run(init?, None, 0)?;
    let expected = |bits: u8| [0, 2, 3, 1].map(|i| i32::from((bits >> i) & 1u8));
    if vm.flags? != expected(defaults) || vm.keys.len() != keys.len() {
        return None;
    }
    if let Some(requested) = requested {
        for (i, key) in keys.iter().enumerate() {
            let id = vm.keys.iter().position(|k| k == key)? as i32 + 1;
            if (requested ^ defaults) & (1 << i) != 0 {
                vm.flags = None;
                vm.run(click?, Some(id), 0)?;
                if vm.keys.len() != keys.len() {
                    return None;
                }
            }
        }
        let [right, left, shift, wheel] = vm.flags?.map(|v| v as u8);
        return Some((requested & 0xf0) | right | (wheel << 1) | (left << 2) | (shift << 3));
    }
    for (i, key) in keys.iter().enumerate() {
        let id = vm.keys.iter().position(|k| k == key)? as i32 + 1;
        for bits in [defaults ^ (1 << i), defaults] {
            vm.flags = None;
            vm.run(click?, Some(id), 0)?;
            if vm.flags? != expected(bits) || vm.keys.len() != keys.len() {
                return None;
            }
        }
    }
    Some(defaults)
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasmparser::Operator::*;

    #[test]
    fn settings_toggle_drives_only_the_matching_button() {
        let mut vm = Settings {
            fuel: 128,
            globals: vec![1],
            functions: vec![vec![
                LocalGet { local_index: 0 },
                I32Const { value: 7 },
                I32Eq,
                If {
                    blockty: wasmparser::BlockType::Empty,
                },
                GlobalGet { global_index: 0 },
                I32Eqz,
                GlobalSet { global_index: 0 },
                End,
                End,
            ]],
            ..Default::default()
        };
        for (id, expected) in [(6, 1), (7, 0), (7, 1)] {
            vm.run(0, Some(id), 0).unwrap();
            assert_eq!(vm.globals[0], expected);
        }
    }

    #[test]
    fn rejects_recursion_bad_addresses_and_exhaustion() {
        let mut vm = Settings {
            fuel: 100,
            page: b"mt_rmb",
            functions: vec![vec![Call { function_index: 0 }, End]],
            ..Default::default()
        };
        assert_eq!(vm.text(0, 6), Some("mt_rmb"));
        assert_eq!(vm.text(-1, 6), None);
        assert_eq!(vm.text(0, 7), None);
        assert!(vm.run(0, None, 0).is_none());
        vm.fuel = 0;
        vm.functions[0] = vec![End];
        assert!(vm.run(0, None, 0).is_none());
    }
}

//! Live UI pilot: one canonical WASM module exporting margin(width: i32) -> i32.
//! Decode only a straight-line expression, without memory, imports, calls or JIT.
const PREFIX: &[u8] =
    b"\0asm\x01\0\0\0\x01\x06\x01\x60\x01\x7f\x01\x7f\x03\x02\x01\0\x07\x0a\x01\x06margin\0\0\x0a";

pub struct Margin(Vec<u8>);

impl Margin {
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let &[section, 1, body, 0, ref code @ ..] = bytes.strip_prefix(PREFIX)? else {
            return None;
        };
        if code.len() > 64
            || usize::from(section) != code.len() + 3
            || usize::from(body) != code.len() + 1
        {
            return None;
        }
        let program = Self(code.to_vec());
        program.run(0)?;
        Some(program)
    }

    pub fn run(&self, width: i32) -> Option<i32> {
        let mut stack = [0i32; 8];
        let mut n = 0usize;
        let mut ops = self.0.iter().copied();
        while let Some(op) = ops.next() {
            match op {
                0x20 if ops.next()? == 0 && n < 8 => {
                    stack[n] = width;
                    n += 1;
                }
                0x41 if n < 8 => {
                    let value = ops.next()?;
                    if value > 63 {
                        return None;
                    }
                    stack[n] = i32::from(value);
                    n += 1;
                }
                0x48 | 0x6a | 0x6b | 0x6c if n >= 2 => {
                    n -= 1;
                    let (a, b) = (stack[n - 1], stack[n]);
                    stack[n - 1] = match op {
                        0x48 => i32::from(a < b),
                        0x6a => a.wrapping_add(b),
                        0x6b => a.wrapping_sub(b),
                        _ => a.wrapping_mul(b),
                    };
                }
                0x1b if n >= 3 => {
                    n -= 2;
                    if stack[n + 1] == 0 {
                        stack[n - 1] = stack[n];
                    }
                }
                0x0b if n == 1 && ops.len() == 0 => return Some(stack[0]),
                _ => return None,
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn responsive_and_fail_closed() {
        let mut bytes = PREFIX.to_vec();
        bytes.extend([
            17, 1, 15, 0, 65, 12, 65, 18, 32, 0, 65, 30, 65, 20, 108, 72, 27, 11,
        ]);
        wasmparser::Validator::new().validate_all(&bytes).unwrap();
        let program = Margin::parse(&bytes).unwrap();
        assert_eq!(program.run(599), Some(12));
        assert_eq!(program.run(600), Some(18));
        bytes[PREFIX.len() + 4] = 0x10; // call
        assert!(Margin::parse(&bytes).is_none());
        assert!(Margin::parse(&bytes[..bytes.len() - 1]).is_none());
    }
}

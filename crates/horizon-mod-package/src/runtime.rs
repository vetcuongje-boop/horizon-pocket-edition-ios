//! The native mods compiled into a game, and their executable-adjacent packages.
use crate::{
    Manifest,
    mod_list::NATIVE_DIR,
    packages::{self, AdjacentManifest, ReadError},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

use mod_vocab::__private::native::BuiltMod;

/// Validated once before installing hooks. Vanilla explicitly supplies an empty inventory.
#[derive(Debug, Default)]
pub struct Runtime {
    built: &'static [BuiltMod],
    packages: Vec<AdjacentManifest>,
}

impl Runtime {
    pub fn built(&self) -> &'static [BuiltMod] {
        self.built
    }

    pub fn packages(&self) -> &[AdjacentManifest] {
        &self.packages
    }

    /// The compiled mods `on` says the player runs, with every mod those require. The others leave
    /// the start whole: no code installed, no content read and no assets fetched for a mod that is
    /// off. An app carries every mod of its catalog (docs/ios.md), so a start that loads what is
    /// off as well pays for all of them, and one pair that can't run together stops it. Turning
    /// one on takes effect at the next start.
    ///
    /// Of two that are on and own the same namespace (two ports of one mod) the first runs: the
    /// content of both is refused as a whole start's error. What requires the other goes with it.
    pub fn switched_on(self, on: impl Fn(&str) -> bool) -> Self {
        let mut kept: BTreeSet<String> = self
            .packages
            .iter()
            .map(|package| &package.manifest.id)
            .filter(|id| on(id))
            .cloned()
            .collect();
        let mut asking: Vec<String> = kept.iter().cloned().collect();
        while let Some(id) = asking.pop() {
            let Some(package) = self.packages.iter().find(|p| p.manifest.id == id) else {
                continue;
            };
            for (required, dependency) in &package.manifest.dependencies {
                if !dependency.details().optional && kept.insert(required.clone()) {
                    asking.push(required.clone());
                }
            }
        }
        let mut owners: BTreeMap<&str, &str> = BTreeMap::new();
        for package in &self.packages {
            let m = &package.manifest;
            if !kept.contains(&m.id) {
                continue;
            }
            if let Some((namespace, first)) = m
                .owned_namespaces()
                .find_map(|namespace| owners.get_key_value(namespace))
            {
                eprintln!(
                    "Horizon: {} is left out: {first} has its namespace {namespace}; turn one of them off",
                    m.id
                );
                kept.remove(&m.id);
                continue;
            }
            owners.extend(
                m.owned_namespaces()
                    .map(|namespace| (namespace, m.id.as_str())),
            );
        }
        loop {
            let stranded = self
                .packages
                .iter()
                .map(|package| &package.manifest)
                .filter(|m| kept.contains(&m.id))
                .find_map(|m| {
                    let (required, _) = m.dependencies.iter().find(|(id, dependency)| {
                        !dependency.details().optional
                            && !kept.contains(*id)
                            && self.built.iter().any(|built| built.id == id.as_str())
                    })?;
                    Some((m.id.clone(), required.clone()))
                });
            let Some((id, required)) = stranded else {
                break;
            };
            eprintln!("Horizon: {id} is left out with {required}, which it requires");
            kept.remove(&id);
        }
        let built: Vec<_> = self
            .built
            .iter()
            .filter(|m| kept.contains(m.id))
            .copied()
            .collect();
        Self {
            // Once a process: the engine takes its mods at its only start.
            built: Vec::leak(built),
            packages: self
                .packages
                .into_iter()
                .filter(|package| kept.contains(&package.manifest.id))
                .collect(),
        }
    }

    pub fn load(executable: &Path, built: &'static [BuiltMod]) -> Result<Self, RuntimeError> {
        let root = executable.with_file_name(NATIVE_DIR);
        let mut packages = Vec::with_capacity(built.len());
        let mut refused = Vec::new();
        for expected in built {
            let path = root.join(expected.id);
            match packages::read_native(&path) {
                Ok(package) => {
                    let m = &package.manifest;
                    if m.id != expected.id
                        || m.version != expected.version
                        || m.side != expected.side
                    {
                        refused.push(PackageError::Identity {
                            expected: *expected,
                            path,
                            found: Box::new(package.manifest),
                        });
                    } else {
                        packages.push(package);
                    }
                }
                Err(source) => refused.push(PackageError::Read {
                    expected: *expected,
                    source,
                }),
            }
        }
        if refused.is_empty() {
            Ok(Self { built, packages })
        } else {
            Err(RuntimeError { refused })
        }
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum PackageError {
    Read {
        expected: BuiltMod,
        source: ReadError,
    },
    Identity {
        expected: BuiltMod,
        path: PathBuf,
        found: Box<Manifest>,
    },
}

#[derive(Debug)]
pub struct RuntimeError {
    pub refused: Vec<PackageError>,
}

impl std::fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Compiled native mods cannot be loaded:")?;
        for problem in &self.refused {
            match problem {
                PackageError::Read { expected, source } => {
                    writeln!(f, "{} {}: {source}", expected.id, expected.version)?;
                }
                PackageError::Identity {
                    expected,
                    path,
                    found,
                } => {
                    writeln!(
                        f,
                        "{} {} ({:?}) requires its code package at {}; found {} {} ({:?})",
                        expected.id,
                        expected.version,
                        expected.side,
                        path.display(),
                        found.id,
                        found.version,
                        found.side
                    )?;
                }
            }
        }
        write!(
            f,
            "Restore the packages exported with this executable, or rebuild it."
        )
    }
}
impl std::error::Error for RuntimeError {}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_vocab::Side;

    const BUILT: &[BuiltMod] = &[
        BuiltMod {
            id: "machines",
            version: "1.2.3",
            side: Side::Both,
        },
        BuiltMod {
            id: "local",
            version: "2.0.0",
            side: Side::Client,
        },
    ];

    struct Fixture(PathBuf);
    impl Fixture {
        fn new(label: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "horizon-native-runtime-{}-{label}",
                std::process::id()
            ));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn package(&self, expected: BuiltMod, native: bool) -> PathBuf {
            let path = self.0.join(NATIVE_DIR).join(expected.id);
            std::fs::create_dir_all(&path).unwrap();
            let mut text = format!(
                "id = '{}'\nname = 'A mod'\nversion = '{}'\napi = '0.2'\nside = '{}'\ncapabilities = ['registries']\n",
                expected.id,
                expected.version,
                if expected.side == Side::Both {
                    "both"
                } else {
                    "client"
                }
            );
            if native {
                text += &format!(
                    "[native]\ngame = '26.3'\nhorizon = '{}'\nmixins = '{}'\n",
                    "a".repeat(40),
                    "b".repeat(40)
                );
                std::fs::write(
                    path.join("Cargo.toml"),
                    "[package]\nname = 'different_name'\nversion = '9.9.9'\n",
                )
                .unwrap();
                std::fs::create_dir_all(path.join("src")).unwrap();
                std::fs::write(path.join("src/lib.rs"), "// native code").unwrap();
            }
            std::fs::write(path.join("horizon-mod.toml"), text).unwrap();
            path
        }
        fn load(&self) -> Result<Runtime, RuntimeError> {
            Runtime::load(&self.0.join("horizon-engine"), BUILT)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn packages_follow_the_executable_and_manifest_not_cargo_identity() {
        let f = Fixture::new("identity");
        for expected in BUILT {
            f.package(*expected, true);
        }
        let runtime = f.load().unwrap();
        assert_eq!(runtime.packages.len(), 2);
        assert_eq!(runtime.packages[0].manifest.id, "machines");
        assert_eq!(runtime.packages[0].manifest.version, "1.2.3");
        assert_eq!(
            runtime.packages[0].path,
            f.0.join(NATIVE_DIR).join("machines")
        );
    }

    /// An app's catalog mods are all compiled in, and only the player's run.
    #[test]
    fn a_mod_that_is_off_stays_out_of_the_start_unless_one_that_is_on_requires_it() {
        const APP: &[BuiltMod] = &[
            BuiltMod {
                id: "addon",
                version: "1.0.0",
                side: Side::Both,
            },
            BuiltMod {
                id: "base",
                version: "1.0.0",
                side: Side::Both,
            },
            BuiltMod {
                id: "other",
                version: "1.0.0",
                side: Side::Both,
            },
        ];
        let f = Fixture::new("switched");
        for expected in APP {
            let path = f.package(*expected, true).join("horizon-mod.toml");
            if expected.id == "addon" {
                let text = std::fs::read_to_string(&path).unwrap()
                    + "[dependencies]\nbase = '^1'\nother = { version = '^1', optional = true }\n";
                std::fs::write(&path, text).unwrap();
            }
        }
        let kept = |on: &[&str]| {
            let runtime = Runtime::load(&f.0.join("horizon-engine"), APP)
                .unwrap()
                .switched_on(|id| on.contains(&id));
            let built: Vec<_> = runtime.built().iter().map(|m| m.id).collect();
            let packages: Vec<_> = runtime
                .packages()
                .iter()
                .map(|p| p.manifest.id.clone())
                .collect();
            assert_eq!(built, packages);
            built
        };
        assert!(kept(&[]).is_empty());
        assert_eq!(kept(&["other"]), ["other"]);
        assert_eq!(kept(&["addon"]), ["addon", "base"]);
        assert_eq!(
            kept(&["addon", "base", "other"]),
            ["addon", "base", "other"]
        );
    }

    /// Two ports of one mod in the same app stopped every start of it, both of them off.
    #[test]
    fn of_two_mods_with_one_namespace_the_first_runs_and_the_other_goes_with_what_requires_it() {
        const APP: &[BuiltMod] = &[
            BuiltMod {
                id: "dragons",
                version: "1.0.0",
                side: Side::Both,
            },
            BuiltMod {
                id: "dragons_again",
                version: "1.0.0",
                side: Side::Both,
            },
            BuiltMod {
                id: "saddles",
                version: "1.0.0",
                side: Side::Both,
            },
        ];
        let f = Fixture::new("namespace");
        for expected in APP {
            let path = f.package(*expected, true).join("horizon-mod.toml");
            let text = std::fs::read_to_string(&path).unwrap();
            let text = match expected.id {
                "dragons_again" => format!("namespaces = ['dragons']\n{text}"),
                "saddles" => format!("{text}[dependencies]\ndragons_again = '^1'\n"),
                _ => text,
            };
            std::fs::write(&path, text).unwrap();
        }
        let kept = |on: &[&str]| -> Vec<_> {
            let runtime = Runtime::load(&f.0.join("horizon-engine"), APP)
                .unwrap()
                .switched_on(|id| on.contains(&id));
            runtime.built().iter().map(|m| m.id).collect()
        };
        assert!(kept(&[]).is_empty());
        assert_eq!(kept(&["dragons_again"]), ["dragons_again"]);
        assert_eq!(kept(&["saddles"]), ["dragons_again", "saddles"]);
        assert_eq!(kept(&["dragons", "dragons_again"]), ["dragons"]);
        assert_eq!(kept(&["dragons", "saddles"]), ["dragons"]);
    }

    #[test]
    fn every_missing_package_is_named_in_one_refusal() {
        let f = Fixture::new("missing");
        let error = f.load().unwrap_err();
        assert_eq!(error.refused.len(), 2);
        let message = error.to_string();
        for expected in BUILT {
            assert!(message.contains(expected.id), "{message}");
        }
        assert!(message.contains("Restore the packages"));
    }

    #[test]
    fn changing_an_identity_version_or_side_refuses_startup() {
        for (label, changed) in [
            (
                "id",
                BuiltMod {
                    id: "other",
                    ..BUILT[0]
                },
            ),
            (
                "version",
                BuiltMod {
                    version: "1.2.4",
                    ..BUILT[0]
                },
            ),
            (
                "side",
                BuiltMod {
                    side: Side::Client,
                    ..BUILT[0]
                },
            ),
        ] {
            let f = Fixture::new(label);
            let changed_path = f.package(changed, true);
            if changed.id != BUILT[0].id {
                std::fs::rename(changed_path, f.0.join(NATIVE_DIR).join(BUILT[0].id)).unwrap();
            }
            f.package(BUILT[1], true);
            let error = f.load().unwrap_err();
            assert!(
                matches!(&error.refused[..], [PackageError::Identity { expected, .. }] if expected.id == "machines")
            );
        }
    }

    #[test]
    fn a_content_package_cannot_replace_a_compiled_code_mod() {
        let f = Fixture::new("content");
        f.package(BUILT[0], false);
        f.package(BUILT[1], true);
        assert!(matches!(
            &f.load().unwrap_err().refused[..],
            [PackageError::Read { source: ReadError::NotNative { id, .. }, .. }] if id == "machines"
        ));
    }

    #[test]
    fn a_corrupt_manifest_is_not_treated_as_an_unmodded_build() {
        let f = Fixture::new("corrupt");
        let path = f.package(BUILT[0], true);
        std::fs::write(path.join("horizon-mod.toml"), "not a manifest").unwrap();
        f.package(BUILT[1], true);
        assert!(matches!(
            &f.load().unwrap_err().refused[..],
            [PackageError::Read { .. }]
        ));
    }
}

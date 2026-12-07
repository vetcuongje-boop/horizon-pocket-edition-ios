import tempfile
import tomllib
import unittest
from pathlib import Path

from tools import ios_native_sdk as sdk
from tools import ios_native_sdk_ports as ports


class IosNativeSdkTests(unittest.TestCase):
    def test_self_test_passes(self) -> None:
        sdk.self_test()

    def test_rebase_manifest_root_preserves_top_level_assets_and_data(self) -> None:
        raw = {
            "horizon/native/horizon-mod.toml": (
                b'id = "ender_undertow_cinematic"\nversion = "0.1.0-beta.2"\nside = "both"\n'
                b'[native]\ngame = "26.3"\nhorizon = "a"\n'
            ),
            "horizon/native/Cargo.toml": (
                b'[package]\nname = "ender-undertow"\nversion = "0.1.0"\nedition = "2024"\n'
                b'[dependencies]\nhorizon-mod-api = { path = ".horizon/sdk/api/crates/horizon-mod-api" }\n'
                b'\n[workspace]\n'
            ),
            "horizon/native/src/lib.rs": b"#[horizon_mod]\npub struct M;\n",
            "assets/ender_undertow_cinematic/lang/en_us.json": b"{}",
            "data/ender_undertow_cinematic/tags/test.json": b"{}",
        }
        rebased = sdk.rebase_manifest_root(raw)
        p = sdk.plan(rebased)
        self.assertEqual((p["id"], p["version"], p["side"]), ("ender_undertow_cinematic", "0.1.0-beta.2", "Both"))
        self.assertIn("assets/ender_undertow_cinematic/lang/en_us.json", rebased)
        self.assertIn("data/ender_undertow_cinematic/tags/test.json", rebased)

    def test_universal_viewer_port_strips_mixin_and_embeds_map_palette(self) -> None:
        raw = {
            "horizon-mod.toml": (
                b'id = "universal_viewer"\nversion = "0.2.1"\nside = "client"\n'
                b'[native]\ngame = "26.3"\nhorizon = "a"\n'
                b'[[native.mixin]]\ntarget = "maps"\nhelper = "src/mixins/vanilla_map.rs"\n'
            ),
            "Cargo.toml": (
                b'[package]\nname = "mod-universal_viewer"\nversion = "0.2.1"\nedition = "2024"\n'
                b'[dependencies]\nhorizon-mod-api = { path = ".horizon/sdk/api/crates/horizon-mod-api" }\n'
            ),
            "src/lib.rs": (
                b"#[mod_api::horizon_mod]\npub struct M;\n"
                b"fn to_rgba(colors: &[u8]) -> Option<Vec<u8>> {\n    let palette = PALETTE.get()?;\n    None\n}\n"
                b"fn tooltip_box(draw: &mut dyn DrawContext, rect: [f32; 4]) {\n"
                b"    let [x, y, w, h] = rect;\n"
                b"    draw.fill_gradient([x - 3.0, y - 3.0, 1.0, h + 6.0], TIP_TOP, TIP_BOTTOM);\n"
                b"    draw.fill_gradient([x + w + 2.0, y - 3.0, 1.0, h + 6.0], TIP_TOP, TIP_BOTTOM);\n"
                b"}\n"
            ),
            "src/mixins/vanilla_map.rs": b"fn patch() {}\n",
        }
        adapted = ports.adapt_for_ios(raw)
        p = sdk.plan(adapted)
        self.assertEqual((p["id"], p["version"]), ("universal_viewer", "0.2.1"))
        self.assertNotIn("src/mixins/vanilla_map.rs", adapted)
        self.assertIn(b"BASE_MAP_COLORS", adapted["src/lib.rs"])
        self.assertNotIn(b"fill_gradient", adapted["src/lib.rs"])
        self.assertIn(b"fill_vertical_gradient", adapted["src/lib.rs"])
        # Original `raw` remains untouched for `out/horizon-native-mods/`.
        self.assertIn("src/mixins/vanilla_map.rs", raw)

    def test_earshot_and_voice_chat_ports_unpack_subcrates_with_hmod_prefix(self) -> None:
        earshot = {
            "horizon-mod.toml": (
                b'id = "earshot"\nversion = "2.1.3"\nside = "client"\n'
                b'[native]\ngame = "26.3"\nhorizon = "a"\n'
                b'[[native.mixin]]\ntarget = "lan"\nhelper = "src/mixins/server_packet.rs"\n'
            ),
            "Cargo.toml": (
                b'[package]\nname = "mod-earshot"\nversion = "2.1.3"\nedition = "2024"\n'
                b'[dependencies]\nhorizon-mod-api = { path = ".horizon/sdk/api/crates/horizon-mod-api" }\n'
                b'earshot-core = { path = "src/core" }\nserde_json = "1"\n'
            ),
            "src/lib.rs": (
                b"#[mod_api::horizon_mod]\nimpl Hooks for Earshot {\n"
                b"    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {\n"
                b"        for (id, _, key) in client::KEYS {\n"
                b'            r.register_key_mapping(KeyRegistration::new(id, key).label(&format!("{ID}.key.{id}")));\n'
                b"        }\n"
                b'        let _ = r.register_setting(SettingSpec::toggle(client::SETTING_VOICE, format!("{ID}.option.voice_chat"), true));\n'
                b'        let _ = r.register_setting(SettingSpec::toggle(client::SETTING_DEBUG, format!("{ID}.option.debug"), false));\n'
                b"    }\n}\n"
            ),
            "src/client.rs": b"pub fn host_of(address: &str) -> String {\n    address.into()\n}\n",
            "src/server.rs": (
                b"pub fn tick() {\n"
                b"    with_server(|side| {\n"
                b"        let Some(voice) = side.voice.as_ref() else { return };\n"
                b"        let empty = players.is_empty();\n"
                b"        voice.set_players(players);\n"
                b"        if empty {\n"
                b"            side.announced.clear();\n"
                b"        }\n"
                b"    });\n}\n"
            ),
            "src/mixins/server_packet.rs": b"fn patch() {}\n",
            "src/core/Cargo.toml": (
                b'[package]\nname = "earshot-core"\nversion = "2.1.3"\nedition = "2024"\n'
                b'[dependencies]\ncpal = "0.16"\n'
            ),
            "src/core/src/lib.rs": b"pub mod codec;\npub mod audio;\n",
            "src/core/src/codec.rs": b"        let inner = OpusEncoder::new(SAMPLE_RATE as i32, 1, app).map_err(CodecError)?;\n",
            "src/core/src/audio.rs": (
                b"    let mut resampler = Resampler::<1>::new(config.sample_rate.0, SAMPLE_RATE);\n"
                b"                let mut out = Vec::with_capacity(pending.len() * 2);\n"
                b"                while let Some([s]) = resampler.pull(&mut || pending.pop_front()) {\n"
                b"                    out.push(s);\n"
                b"                }\n"
                b"                    let [l, r] = resampler.pull(&mut || q.pop_front()).unwrap_or([0.0, 0.0]);\n"
            ),
        }
        adapted = ports.adapt_for_ios(earshot)
        p = sdk.plan(adapted)
        self.assertEqual(p["subcrates"][0]["pkg_name"], "hmod-earshot--earshot_core")
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            sdk.unpack(root, "earshot", adapted, p)
            sub_toml = tomllib.loads((root / "earshot__earshot_core" / "Cargo.toml").read_text())
            self.assertEqual(sub_toml["lib"]["name"], "earshot_core")
            self.assertIn("MobileMicDsp", (root / "earshot__earshot_core" / "src" / "audio.rs").read_text())
            self.assertIn("use_inband_fec = true", (root / "earshot__earshot_core" / "src" / "codec.rs").read_text())

    def test_find_falls_back_to_bundled_registry_index(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            stale = Path(tmp) / "stale-index.json"
            stale.write_text('{"projects": [], "revoked": []}', encoding="utf-8")
            earshot_file = sdk.find(stale, "earshot", "2.1.3")
            self.assertIn("earshot", earshot_file["url"])
            voice_file = sdk.find(stale, "voice_chat", "1.0.3")
            self.assertIn("voice_chat", voice_file["url"])


if __name__ == "__main__":
    unittest.main()

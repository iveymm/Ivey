"""Source-level integration checks that do not compile Rust locally."""

import configparser
import json
from pathlib import Path
import unittest

REPO = Path(__file__).resolve().parents[1]
DESKTOP_NAME = "io.github.iveymm.ivey.desktop"


class OneClickPackagingTests(unittest.TestCase):
    def test_all_linux_artifacts_install_the_real_desktop_file(self):
        desktop = REPO / "packaging/linux" / DESKTOP_NAME
        parser = configparser.ConfigParser(interpolation=None)
        parser.read(desktop, encoding="utf-8")
        entry = parser["Desktop Entry"]
        self.assertEqual(entry["Exec"], "ivey %u")
        self.assertIn("x-scheme-handler/ivey;", entry["MimeType"])
        self.assertEqual(entry["Icon"], "io.github.iveymm.ivey")
        self.assertEqual(entry["Categories"], "Game;")

        script = (REPO / "packaging/linux/package.sh").read_text(encoding="utf-8")
        self.assertIn('app_id=io.github.iveymm.ivey', script)
        self.assertIn('"$repo/packaging/linux/$app_id.desktop"', script)
        manifest = json.loads((REPO / "packaging/linux/flatpak.json").read_text(encoding="utf-8"))
        commands = "\n".join(manifest["modules"][0]["build-commands"])
        self.assertIn(DESKTOP_NAME, commands)
        self.assertIn("--talk-name=org.freedesktop.Flatpak", manifest["finish-args"])
        self.assertIn("install -Dm755 host-command /app/bin/steam", commands)

    def test_registration_uses_host_mime_and_exported_flatpak_desktop(self):
        source = (REPO / "src/oneclick.rs").read_text(encoding="utf-8")
        self.assertIn(f'const FLATPAK_FILE: &str = "{DESKTOP_NAME}";', source)
        self.assertIn('Command::new("flatpak-spawn")', source)
        self.assertIn('cmd.args(["--host", "xdg-mime"]);', source)
        self.assertIn('let target = if flatpak() { FLATPAK_FILE } else { FILE };', source)
        self.assertNotIn("io.github.nyakokitsu.ivey.desktop", source)

    def test_linux_cleanup_only_removes_owned_registration(self):
        source = (REPO / "src/oneclick.rs").read_text(encoding="utf-8")
        self.assertIn('const OWNER: &str = "X-Ivey-OneClick=true";', source)
        self.assertIn('if old.lines().any(|line| line == OWNER)', source)
        self.assertIn('if current != target {', source)
        self.assertIn('restore_default(', source)

    def test_windows_installers_register_candidates_without_stealing_default(self):
        iss = (REPO / "packaging/windows/ivey.iss").read_text(encoding="utf-8")
        self.assertIn('Software\\Classes\\Ivey.ivey', iss)
        self.assertIn('Software\\RegisteredApplications', iss)
        self.assertNotIn('Subkey: "Software\\Classes\\ivey"', iss)
        wix = (REPO / "packaging/windows/ivey.wxs").read_text(encoding="utf-8")
        self.assertIn('Software\\Classes\\Ivey.ivey', wix)
        self.assertIn('Software\\RegisteredApplications', wix)
        self.assertNotIn('Key="Software\\Classes\\ivey"', wix)
        self.assertIn('URLAssociations', wix)
        self.assertIn('<ComponentRef Id="UrlHandlerCandidate" />', wix)
        self.assertIn('RegQueryStringValue(HKCU', iss)
        self.assertIn("Owner = '1'", iss)
        self.assertIn('CompareText(Command,', iss)

    def test_windows_runtime_does_not_delete_foreign_protocol(self):
        source = (REPO / "src/oneclick.rs").read_text(encoding="utf-8")
        self.assertIn('const OWNER: PCWSTR = w!("IveyOneClickOwner");', source)
        self.assertIn('if owned_by_current_exe()?', source)
        self.assertIn('key_exists(HKEY_CLASSES_ROOT, w!("ivey"))?', source)
        self.assertIn('RegDeleteTreeW(HKEY_CURRENT_USER, KEY)', source)

    def test_license_and_existing_steam_wrapper_remain(self):
        license_text = (REPO / "LICENSE").read_text(encoding="utf-8")
        self.assertIn("GNU GENERAL PUBLIC LICENSE", license_text)
        self.assertIn("Version 3", license_text)
        source = (REPO / "src/shortcut.rs").read_text(encoding="utf-8")
        self.assertIn('include_str!("steam-run-flatpak.sh")', source)
        self.assertIn("flatpak run", (REPO / "src/steam-run-flatpak.sh").read_text(encoding="utf-8"))

    def test_translations_remain_valid_json(self):
        for path in (REPO / "assets/lang").glob("*.json"):
            with self.subTest(path=path.name):
                strings = json.loads(path.read_text(encoding="utf-8"))
                self.assertIn("ivey {0}. Named after Ivy, who was named after the ivy.", strings)


if __name__ == "__main__":
    unittest.main()

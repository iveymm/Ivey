"""Host-side Steam wrapper contract, without compiling Rust or requiring Flatpak."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

WRAPPER = Path(__file__).resolve().parents[1] / "src/steam-run-flatpak.sh"
APP_ID = "io.github.iveymm.ivey"


class SteamWrapperTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.bin = self.root / "bin"
        self.bin.mkdir()
        flatpak = self.bin / "flatpak"
        flatpak.write_text("#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$TRACE\"\n"
                           "[ \"${FAIL_PREP:-0}\" = 0 ] || exit 1\n"
                           "printf '%s' \"${PREP_RESULT:-}\"\n")
        flatpak.chmod(0o755)
        game = self.bin / "game"
        game.write_text("#!/bin/sh\npython3 -c 'import json, os, sys; "
                        "open(os.environ[\"GAME_TRACE\"], \"w\").write(json.dumps({"
                        "\"args\": sys.argv[1:], \"cwd\": os.getcwd(), "
                        "\"steam\": os.environ.get(\"SteamAppId\")}))' \"$@\"\n")
        game.chmod(0o755)
        self.env = dict(os.environ, PATH=f"{self.bin}:{os.environ['PATH']}",
                        TRACE=str(self.root / "flatpak-args"),
                        GAME_TRACE=str(self.root / "game.json"), SteamAppId="1422450")

    def launch(self, *args, **env):
        result = subprocess.run(["sh", str(WRAPPER), str(self.bin / "game"), *args],
                                cwd=self.root, env=dict(self.env, **env), capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        game = json.loads((self.root / "game.json").read_text())
        return game, (self.root / "flatpak-args").read_text().splitlines()

    def test_prepares_in_flatpak_but_executes_original_game_on_host(self):
        game, argv = self.launch("arg with space", "single'quote", "%literal", PREP_RESULT="log")
        self.assertEqual(game, {"args": ["arg with space", "single'quote", "%literal", "-condebug"],
                                "cwd": str(self.root), "steam": "1422450"})
        self.assertEqual(argv, ["run", APP_ID, "steam-prep", "--", str(self.bin / "game"),
                                "arg with space", "single'quote", "%literal"])

    def test_failed_preparation_does_not_block_unmodified_game(self):
        game, _ = self.launch("-novid", FAIL_PREP="1", PREP_RESULT="log")
        self.assertEqual(game["args"], ["-novid"])

    def test_rust_generator_embeds_tested_script_for_flatpak_only(self):
        source = (WRAPPER.parent / "shortcut.rs").read_text()
        self.assertIn('if flatpak {', source)
        self.assertIn('include_str!("steam-run-flatpak.sh")', source)
        self.assertIn('Path::new("/.flatpak-info").is_file()', source)
        subprocess.run(["sh", "-n", str(WRAPPER)], check=True)

    def test_no_log_request_keeps_arguments_unchanged(self):
        game, _ = self.launch("-condebug", "other", PREP_RESULT="")
        self.assertEqual(game["args"], ["-condebug", "other"])

    def test_custom_ivey_home_is_forwarded_to_flatpak(self):
        _, argv = self.launch(IVEY_HOME="/home/a space/data")
        self.assertEqual(argv[:3], ["run", "--env=IVEY_HOME=/home/a space/data", APP_ID])


if __name__ == "__main__":
    unittest.main()

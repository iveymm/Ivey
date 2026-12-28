"""The Linux packager must not require Python newer than 3.10."""

import os
from pathlib import Path
import subprocess
import tempfile
import unittest


REPO = Path(__file__).resolve().parents[1]


class LinuxPackagingPythonCompatibilityTest(unittest.TestCase):
    def test_runner_has_flatpak_builder_with_modern_appstream_compose(self):
        workflow = (REPO / '.github/workflows/package-linux.yml').read_text(encoding='utf-8')
        self.assertIn('runs-on: ubuntu-24.04', workflow)
        self.assertNotIn('runs-on: ubuntu-22.04', workflow)

    def test_inspection_step_does_not_require_python_311_tomllib(self):
        workflow = (REPO / '.github/workflows/package-linux.yml').read_text(encoding='utf-8')
        self.assertNotIn('tomllib', workflow)

    def test_version_read_does_not_require_python_311_tomllib(self):
        with tempfile.TemporaryDirectory() as temp:
            # Python 3.10 does not provide tomllib. Block it on newer hosts too.
            Path(temp, "sitecustomize.py").write_text(
                "import builtins\n"
                "_original_import = builtins.__import__\n"
                "def _import(name, *args, **kwargs):\n"
                "    if name == 'tomllib':\n"
                "        raise ModuleNotFoundError(\"No module named 'tomllib'\")\n"
                "    return _original_import(name, *args, **kwargs)\n"
                "builtins.__import__ = _import\n",
                encoding="utf-8",
            )
            env = os.environ.copy()
            env["PYTHONPATH"] = temp
            result = subprocess.run(
                ["bash", str(REPO / "packaging/linux/package.sh"),
                 str(Path(temp) / "absent-binary"), str(Path(temp) / "out")],
                env=env, cwd=REPO, capture_output=True, text=True, check=False,
            )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("Missing executable:", result.stderr)
        self.assertNotIn("ModuleNotFoundError", result.stderr)


if __name__ == "__main__":
    unittest.main()

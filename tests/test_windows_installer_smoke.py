"""Keep the MSI shortcut check aligned with its machine-wide install scope."""

from pathlib import Path
import unittest
import xml.etree.ElementTree as ET


ROOT = Path(__file__).resolve().parents[1]


class WindowsInstallerSmokeTests(unittest.TestCase):
    def test_msi_shortcut_check_targets_common_programs(self):
        wix = ET.parse(ROOT / "packaging/windows/ivey.wxs").getroot()
        ns = {"w": "http://schemas.microsoft.com/wix/2006/wi"}
        package = wix.find(".//w:Package", ns)
        assert package is not None
        self.assertEqual(package.get("InstallScope"), "perMachine")
        self.assertIsNotNone(wix.find('.//w:Directory[@Id="ProgramMenuFolder"]', ns))
        self.assertIsNotNone(wix.find('.//w:Shortcut[@Id="IveyStartMenu"]', ns))

        workflow = (ROOT / ".github/workflows/build.yml").read_text(encoding="utf-8")
        smoke = workflow.split("- name: Silent install/uninstall smoke tests", 1)[1].split(
            "- uses: actions/upload-artifact", 1
        )[0]
        self.assertIn("[Environment]::GetFolderPath('CommonPrograms')", smoke)
        self.assertNotIn("Join-Path $env:APPDATA 'Microsoft\\Windows\\Start Menu\\Programs\\ivey\\ivey.lnk'", smoke)


if __name__ == "__main__":
    unittest.main()

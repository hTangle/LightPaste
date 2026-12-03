import importlib.util
import pathlib
import unittest
spec=importlib.util.spec_from_file_location('install_macos',pathlib.Path(__file__).with_name('install-macos.py'))
module=importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
class ArchitectureTests(unittest.TestCase):
 def test_apple_silicon_rejects_intel_only(self):
  self.assertFalse(module.compatible_architecture('arm64',['x86_64']))
 def test_native_and_universal_are_accepted(self):
  self.assertTrue(module.compatible_architecture('arm64',['arm64']))
  self.assertTrue(module.compatible_architecture('arm64',['arm64','x86_64']))
  self.assertTrue(module.compatible_architecture('x86_64',['x86_64']))
if __name__=='__main__':unittest.main()

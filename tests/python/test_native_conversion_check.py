"""Regression tests for the native desktop batch smoke check."""

import importlib.util
from pathlib import Path
import subprocess
import sys
import unittest
from unittest.mock import patch

SCRIPT = Path(__file__).resolve().parents[2] / "scripts/checks/check_native_conversion.py"
SPEC = importlib.util.spec_from_file_location("check_native_conversion", SCRIPT)
CHECK = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHECK)
POPEN = subprocess.Popen


class NativeConversionCheckTests(unittest.TestCase):
    def run_test_worker(self, code):
        def start_worker(args, **kwargs):
            self.assertEqual(args, ["test-desktop", "--batch-worker"])
            return POPEN(
                [sys.executable, "-c", "import json, sys\n"
                 "assert json.loads(sys.stdin.readline())['target'] == 'mathtype'\n" + code],
                **kwargs,
            )

        with patch.object(CHECK.subprocess, "Popen", side_effect=start_worker):
            CHECK.check_worker("test-desktop", {"target": "mathtype"})

    def test_success_with_result_larger_than_a_pipe_buffer(self):
        self.run_test_worker(
            "print(json.dumps({'Item': {'orig_idx': 0, 'result': {'Ok': "
            "{'status': 'ok', 'converted': 1, 'errors': 0}}, "
            "'diagnostics': ['x' * 1048576]}}))"
        )

    def test_silent_success_is_not_a_result(self):
        with self.assertRaisesRegex(RuntimeError, "received 0"):
            self.run_test_worker("pass")

    def test_per_document_error_is_reported_despite_successful_process_exit(self):
        with self.assertRaisesRegex(RuntimeError, "conversion cancelled"):
            self.run_test_worker(
                "print(json.dumps({'Item': {'orig_idx': 0, 'result': "
                "{'Err': 'conversion cancelled'}}}))"
            )

    def test_process_failure_includes_exit_code_and_output(self):
        with self.assertRaisesRegex(RuntimeError, "code 2: worker failed"):
            self.run_test_worker("print('worker failed')\nsys.exit(2)")


if __name__ == "__main__":
    unittest.main()

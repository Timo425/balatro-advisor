"""Main-PC dashboard hooks are optional and failure-isolated. Run: python3 -B -m unittest tests.test_bench_launch"""
import argparse
import contextlib
import io
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import bench_dash  # noqa: E402
import bench_split as split  # noqa: E402
import botrun  # noqa: E402
import colab_run as colab  # noqa: E402


class LocalHook(unittest.TestCase):
    def args(self, **changes):
        values = {"bench": True, "no_dash": False, "label": "bench-gold-test", "dash_port": 0}
        values.update(changes)
        return argparse.Namespace(**values)

    def test_remote_and_opted_out_processes_never_start_a_sidecar(self):
        with mock.patch.object(bench_dash, "ensure_for_local") as ensure:
            with mock.patch.dict(os.environ, {"BAV_BOT_DIR": "/remote/bot"}):
                self.assertIsNone(botrun.start_benchmark_dashboard(self.args()))
            self.assertIsNone(botrun.start_benchmark_dashboard(self.args(no_dash=True)))
            with mock.patch.dict(os.environ, {"BAV_DASH_AUTO": "0"}):
                self.assertIsNone(botrun.start_benchmark_dashboard(self.args()))
        ensure.assert_not_called()

    def test_a_dashboard_error_is_contained(self):
        with tempfile.TemporaryDirectory() as d, mock.patch.object(botrun, "OUT", Path(d) / "bot"), \
                mock.patch.dict(os.environ, {}, clear=False), mock.patch.object(bench_dash, "ensure_for_local", side_effect=OSError("no dashboard")):
            os.environ.pop("BAV_BOT_DIR", None)
            os.environ.pop("BAV_DASH_AUTO", None)
            with contextlib.redirect_stderr(io.StringIO()):
                self.assertIsNone(botrun.start_benchmark_dashboard(self.args()))


class SplitHook(unittest.TestCase):
    def test_split_hook_does_not_use_the_batch_logger_and_contains_failure(self):
        with tempfile.TemporaryDirectory() as d:
            sp = mock.Mock()
            sp.s = {"label": "bench-gold-test", "pilot": False}
            sp.dir = Path(d)
            with mock.patch.object(bench_dash, "ensure_for_split", side_effect=OSError("no dashboard")):
                with contextlib.redirect_stderr(io.StringIO()):
                    self.assertIsNone(split.start_dashboard(sp))
            sp.say.assert_not_called()
            sp.s["pilot"] = True
            self.assertIsNone(split.start_dashboard(sp))

    def test_every_per_attempt_command_opts_out_without_requiring_a_new_flag(self):
        self.assertIn("BAV_DASH_AUTO=0", split.PLAY)
        self.assertIn("BAV_DASH_AUTO=0", colab.RUN)
        self.assertNotIn("--no-dash", split.PLAY)
        self.assertNotIn("--no-dash", colab.run_lines([(None, ["--bench"])]))


class ColabHook(unittest.TestCase):
    def test_pulled_records_start_only_exact_benchmark_labels(self):
        with tempfile.TemporaryDirectory() as d:
            dest = Path(d) / "bot-colab-test"
            dest.mkdir()
            records = [{"label": "bench-gold-a", "seed": "BAVANG01"},
                       {"label": "llm-gold-b", "seed": "BAVANG02"},
                       {"label": "colab-not-a-benchmark", "seed": "BAVANG03"}]
            (dest / "runs.jsonl").write_text("".join(json.dumps(r) + "\n" for r in records))
            references = {}

            def start(directory, label, **kwargs):
                references[label] = {"instance_dir": str(Path(d) / label), "label": label}
                return references[label]

            with mock.patch.multiple(colab, DEST=dest, DASH_DISABLED=False, DASH_PORT=0, DASH_REFERENCES={}, DASH_REGISTERED=False), \
                    mock.patch.object(bench_dash, "ensure_for_local", side_effect=start), \
                    mock.patch.object(colab.atexit, "register"):
                colab.maybe_start_dashboards()
                self.assertEqual(set(references), {"bench-gold-a", "llm-gold-b"})
                self.assertEqual(set(colab.DASH_REFERENCES), set(references))

    def test_no_dash_disables_the_wrapper_hook(self):
        with mock.patch.multiple(colab, DEST=Path("/unused"), DASH_DISABLED=True), \
                mock.patch.object(bench_dash, "ensure_for_local") as ensure:
            colab.maybe_start_dashboards()
        ensure.assert_not_called()


if __name__ == "__main__":
    unittest.main()

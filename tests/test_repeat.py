"""tools/repeat.py: what counts as one outcome."""
import importlib.util
import pathlib
import sys
import unittest

SPEC = importlib.util.spec_from_file_location("repeat", pathlib.Path(__file__).resolve().parent.parent / "tools" / "repeat.py")
repeat = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(repeat)


def run(out, code=0):
    return repeat.outcome([sys.executable, "-c", f"import sys; print({out!r}); sys.exit({code})"])


class Outcome(unittest.TestCase):
    def test_a_run_that_fails_after_its_answer_is_a_failure(self):
        good, bad = run('{"work": 10}'), run('{"work": 10}', 1)
        self.assertTrue(good.startswith("work 10 answer"), good)
        self.assertTrue(bad.startswith("failed (1)"), bad)

    def test_no_answer_is_a_failure(self):
        self.assertTrue(run("nothing").startswith("failed (0)"))

    def test_another_answer_or_work_count_is_another_outcome(self):
        self.assertNotEqual(run('{"work": 10, "best": 1}'), run('{"work": 10, "best": 2}'))
        self.assertNotEqual(run('{"work": 10}'), run('{"work": 11}'))


if __name__ == "__main__":
    unittest.main()

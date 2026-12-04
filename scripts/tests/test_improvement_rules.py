"""Rule tests for scripts/improvement/rules.py, fixed seeds. Run:
python3 -m unittest scripts/tests/test_improvement_rules.py"""
import hashlib
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "improvement"))
import rules  # noqa: E402

SEED = 158


def arms(n, bad=0):
    base = {f"T{i:02d}": True for i in range(n)}
    cand = {t: (i >= bad) for i, t in enumerate(base)}
    return base, cand


class Noninferiority(unittest.TestCase):
    def test_identical_arms_supported(self):
        base, _ = arms(30)
        r = rules.paired_noninferiority(base, dict(base), 0.05, 0.90, SEED)
        self.assertEqual(r["outcome"], "supported")
        self.assertEqual(r["difference"], 0.0)
        self.assertEqual(r["resamples"], 10_000)

    def test_twenty_points_worse_on_30_tasks_contradicted(self):
        base, cand = arms(30, bad=6)
        r = rules.paired_noninferiority(base, cand, 0.05, 0.90, SEED)
        self.assertEqual(r["outcome"], "contradicted")
        self.assertAlmostEqual(r["difference"], -0.2)
        self.assertLess(r["upper_bound"], -0.05)

    def test_three_tasks_unresolved(self):
        base, cand = arms(3)
        r = rules.paired_noninferiority(base, cand, 0.05, 0.90, SEED)
        self.assertEqual(r["outcome"], "unresolved")

    def test_small_drop_straddling_margin_unresolved(self):
        base, cand = arms(30, bad=2)
        r = rules.paired_noninferiority(base, cand, 0.05, 0.90, SEED)
        self.assertEqual(r["outcome"], "unresolved")

    def test_fixed_seed_is_reproducible(self):
        base, cand = arms(30, bad=3)
        a = rules.paired_noninferiority(base, cand, 0.05, 0.90, SEED)
        b = rules.paired_noninferiority(base, cand, 0.05, 0.90, SEED)
        self.assertEqual(a, b)


class McNemar(unittest.TestCase):
    def test_exact_values(self):
        self.assertEqual(rules.exact_mcnemar(0, 0)["p_value"], 1.0)
        self.assertEqual(rules.exact_mcnemar(5, 5)["p_value"], 1.0)
        self.assertAlmostEqual(rules.exact_mcnemar(0, 5)["p_value"], 2 / 32)
        self.assertAlmostEqual(rules.exact_mcnemar(1, 4)["p_value"], 2 * 6 / 32)
        self.assertAlmostEqual(rules.exact_mcnemar(0, 10)["p_value"], 2 / 1024)
        self.assertEqual(rules.exact_mcnemar(2, 8), rules.exact_mcnemar(8, 2) | {"b": 2, "c": 8})


class Others(unittest.TestCase):
    def test_static_ratio(self):
        self.assertEqual(rules.static_ratio(100, 85, 0.90)["outcome"], "supported")
        self.assertEqual(rules.static_ratio(100, 95, 0.90)["outcome"], "contradicted")
        self.assertEqual(rules.static_ratio(None, 95, 0.90)["outcome"], "unresolved")

    def test_regression_majority(self):
        ok = {"a": [True, True, False], "b": [True, True, True]}
        self.assertEqual(rules.regression_majority(ok, 2)["outcome"], "supported")
        bad = {"a": [True, False, False], "b": [True, True, True]}
        r = rules.regression_majority(bad, 2)
        self.assertEqual((r["outcome"], r["failing"]), ("contradicted", ["a"]))
        self.assertEqual(rules.regression_majority({"a": [True]}, 2)["outcome"], "unresolved")
        self.assertEqual(rules.regression_majority({}, 2)["outcome"], "unresolved")

    def test_reference_match_fails_on_changed_source_digest(self):
        doc = b"The refund window is 30 days."
        sha = hashlib.sha256(doc).hexdigest()
        self.assertEqual(rules.reference_match("refund window is  30 days", doc, sha)["outcome"], "supported")
        r = rules.reference_match("refund window is 30 days", doc + b" Changed.", sha)
        self.assertEqual((r["outcome"], r["basis"]), ("contradicted", "source_digest_changed"))
        self.assertEqual(rules.reference_match("not there", doc, sha)["outcome"], "contradicted")

    def test_fields_present(self):
        self.assertEqual(rules.fields_present({"a": 1, "b": "x"}, ["a", "b"])["outcome"], "supported")
        r = rules.fields_present({"a": 1, "b": ""}, ["a", "b"])
        self.assertEqual((r["outcome"], r["missing"]), ("contradicted", ["b"]))
        self.assertEqual(rules.fields_present(None, ["a"])["outcome"], "unresolved")

    def test_human_judgment(self):
        self.assertEqual(rules.human_judgment(None)["outcome"], "unresolved")
        self.assertEqual(rules.human_judgment({"reviewer": "r", "verdict": "accept"})["outcome"], "supported")
        self.assertEqual(rules.human_judgment({"reviewer": "r", "verdict": "reject"})["outcome"], "contradicted")
        self.assertEqual(rules.human_judgment({"verdict": "accept"})["outcome"], "unresolved")


if __name__ == "__main__":
    unittest.main()

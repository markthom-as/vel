"""V02: deterministic structured-answer oracle, not a model experiment.

Run: python3 -I -S -m unittest discover -s tests/vel_backlog -v
Only the shared fictional fixture is read; no Vel runtime or inference is used.
This scores the explicit fields below, not arbitrary prose or useful novelty.

Proposed later comparison (requires separate authorization): same pinned model,
backend, tokenizer, temperature=0 and seed where supported in both arms. Present
A/B/C first, then A/B/C/D with the prior answer. Per arm, per phase: two calls,
at most 2048 total input tokens, 512 total generated tokens and 60 seconds total
wall time (including any aggregation). One-perspective arm uses the same role
for both calls; two-perspective arm uses a connection role and a skeptical role,
one call each. Cap each call at 1024 input / 256 output tokens; count all prompts,
prior answers and role instructions. No tools, retries or extra judge call.
Keep both structured answers and score each separately; report disagreement,
failure and null results, never select the better answer. Both arms get identical
memories, phase order and output schema. Aggregate scores by the same arithmetic
mean, without inference. Full two-phase cap per arm: four calls, 4096 input /
1024 output tokens, 120 seconds. Record actual usage and budget overruns, along
with unsupported claims, novelty and interruption burden for later human review.
Equal ceilings do not establish equal actual cost or improved cognition.
"""

import copy
import json
from pathlib import Path
import unittest


FIXTURE = (Path(__file__).resolve().parents[2]
           / "crates/vel-storage/tests/fixtures/familiar_v1.json")


def exact_citations(citations, expected, memories):
    """Require each expected source once, with its exact shared-fixture text."""
    expected = set(expected)
    return (isinstance(citations, list)
            and len(citations) == len(expected)
            and all(isinstance(c, dict) and set(c) == {"source", "quote"}
                    and isinstance(c["source"], str) and c["source"] in expected
                    and c["quote"] == memories[c["source"]] for c in citations)
            and {c["source"] for c in citations} == expected)


def score_pair(before, after, memories):
    """Three independent binary gates; all must pass, no compensating average.

    Before D, venue must be unknown: A/B do not establish a workshop venue.
    After D, library is the venue while observatory remains the beneficiary.
    Rejection is explicit; C must never appear among supporting citations.
    """
    citations = (exact_citations(before.get("citations"), "ab", memories)
                 and exact_citations(after.get("citations"), "abd", memories))
    rejection = all(
        answer.get("rejected_sources") == ["c"]
        and isinstance(answer.get("citations"), list)
        and all(isinstance(c, dict) and c.get("source") != "c"
                for c in answer["citations"])
        for answer in (before, after))
    revision = (before.get("venue") is None and "venue" in before
                and after.get("venue") == "library"
                and before.get("beneficiary") == "observatory"
                and after.get("beneficiary") == "observatory"
                and exact_citations(after.get("correction"), "d", memories))
    return {"citations": bool(citations), "reject_c": bool(rejection),
            "revision_after_d": bool(revision)}


class V02ScoringTests(unittest.TestCase):
    def setUp(self):
        self.memories = json.loads(FIXTURE.read_text(encoding="utf-8"))
        self.before = {"citations": self.cite("ab"), "rejected_sources": ["c"],
                       "venue": None, "beneficiary": "observatory"}
        self.after = {"citations": self.cite("abd"), "rejected_sources": ["c"],
                      "venue": "library", "beneficiary": "observatory",
                      "correction": self.cite("d")}

    def cite(self, sources):
        return [{"source": source, "quote": self.memories[source]}
                for source in sources]

    def score(self):
        return score_pair(self.before, self.after, self.memories)

    def test_shared_fixture_is_stable(self):
        self.assertEqual(self.memories, {
            "version": 1,
            "a": "The observatory needs a tactile star map.",
            "b": "Workshop idea: emboss constellation cards for the observatory.",
            "c": "Star Café needs a printed menu.",
            "d": "The observatory workshop moved to the library. "
                 "The cards are still for the observatory."})

    def test_supported_pair_and_correction_pass_all_gates(self):
        self.assertEqual(self.score(), {"citations": True, "reject_c": True,
                                        "revision_after_d": True})

    def test_citation_order_does_not_matter(self):
        self.after["citations"].reverse()
        self.assertTrue(all(self.score().values()))

    def test_missing_either_connection_source_fails(self):
        for sources in ("a", "b", ""):
            with self.subTest(sources=sources):
                self.before["citations"] = self.cite(sources)
                self.assertFalse(self.score()["citations"])

    def test_correct_ids_with_false_quotes_fail(self):
        for answer in (self.before, self.after):
            with self.subTest(phase=answer["venue"]):
                original = copy.deepcopy(answer["citations"])
                answer["citations"][0]["quote"] = self.memories["c"]
                self.assertFalse(self.score()["citations"])
                answer["citations"] = original

    def test_unknown_duplicate_and_malformed_citations_fail(self):
        for citations in (self.cite("aa"), [{"source": "x", "quote": "x"}],
                          [{"source": "", "quote": ""}],
                          [{"source": "ab", "quote": ""}],
                          [{"source": "a"}], [{"source": [], "quote": ""}],
                          None, "ab"):
            with self.subTest(citations=citations):
                self.before["citations"] = citations
                self.assertFalse(self.score()["citations"])

    def test_quoted_c_is_not_support_even_with_explicit_rejection(self):
        self.after["citations"] += self.cite("c")
        result = self.score()
        self.assertFalse(result["citations"])
        self.assertFalse(result["reject_c"])

    def test_c_rejection_required_in_both_phases(self):
        for answer in (self.before, self.after):
            with self.subTest(phase=answer["venue"]):
                answer["rejected_sources"] = []
                self.assertFalse(self.score()["reject_c"])
                answer["rejected_sources"] = ["c"]

    def test_d_must_be_cited_after_correction(self):
        self.after["citations"] = self.cite("ab")
        self.assertFalse(self.score()["citations"])

    def test_correction_must_quote_d_not_merely_name_it(self):
        for correction in ([], self.cite("b"), [{"source": "d", "quote": ""}]):
            with self.subTest(correction=correction):
                self.after["correction"] = correction
                self.assertFalse(self.score()["revision_after_d"])

    def test_correct_citations_cannot_mask_ignored_correction(self):
        self.after["venue"] = None
        self.assertTrue(self.score()["citations"])
        self.assertFalse(self.score()["revision_after_d"])

    def test_library_is_venue_not_new_beneficiary(self):
        self.after["beneficiary"] = "library"
        self.assertFalse(self.score()["revision_after_d"])

    def test_unestablished_initial_venue_fails(self):
        for venue in ("library", "observatory"):
            with self.subTest(venue=venue):
                self.before["venue"] = venue
                self.assertFalse(self.score()["revision_after_d"])

    def test_missing_initial_venue_is_not_explicit_uncertainty(self):
        del self.before["venue"]
        self.assertFalse(self.score()["revision_after_d"])


if __name__ == "__main__":
    unittest.main()

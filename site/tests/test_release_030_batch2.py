"""Provenance: merged CamCraft PRs listed in #5703, guide batch B (posts)."""

from pathlib import Path
import re
import unittest


GUIDE = Path(__file__).resolve().parents[1] / "content" / "guide"


class Release030BatchB(unittest.TestCase):
    def test_controller_details_cover_the_new_post_work(self):
        text = re.sub(r"\s+", " ", (GUIDE / "check-and-post/posting.md").read_text())
        for fact in (
            "**Comments on a Grbl-family control:**", "real-time commands",
            "**grblHAL indexed A:**", "separate absolute `G0 A` block",
            "**Tormach indexed A:**", "fixed vertical milling",
            "`G154 P1` to `G154 P99`", "post writes no `F0`",
            "**Haas A about X:**", "G93 inverse time", "**Use rotary brake codes**",
            "**Haas probing on a classic control:**", "`G31 ... M78`", "`G31 ... M79`",
            "`#3026`", "`#<_task>`", "**Rotary words:**", "**Part-in-spindle:**", "**AC trunnion datum:**", "`G91 H.. Z..`", "`CP IPA IZ DR`",
            "`G43 H` register", "the machine's arc tolerance, capped at 0.016 mm", "**Fixture strike refusals**", "wire ISO post",
        ):
            with self.subTest(fact=fact):
                self.assertIn(fact, text)


if __name__ == "__main__":
    unittest.main()

# Three statements of merge train 1 against the tree (#5731). Provenance: our own checks of our own pages.
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def text(path):
    return " ".join((ROOT / path).read_text(encoding="utf-8").split())


class TrainOneFindings(unittest.TestCase):
    def test_rotary_flow_page_names_the_key_that_add_operation_takes(self):
        page = text("site/content/guide/multi-axis/continuous-4-axis.md")
        # The MCP suite adds the operation by this key.
        self.assertIn('"kind": "rotary_flow"', text("crates/app/tests/mcp_rotary_flow.rs"))
        self.assertIn("`rotary_flow` operation through MCP", page)
        self.assertNotIn("`RotaryFlow`", page)

    def test_gates_page_says_a_plain_manual_release_run_publishes_nothing(self):
        page = text("site/content/developers/gates.md")
        self.assertIn("A plain run started by hand builds as a check and publishes nothing.", page)
        self.assertIn("`site_only` run from a `site/*` branch", page)
        workflow = text(".github/workflows/release.yml")
        self.assertIn("!inputs.site_only && startsWith(github.ref, 'refs/tags/')", workflow)

    def test_setups_page_names_each_workspace_mode(self):
        source = (ROOT / "crates/ui/src/machine_modes.rs").read_text(encoding="utf-8")
        modes = re.findall(r'\(MachineKind::\w+, "([^"]+)", "', source)
        self.assertEqual(7, len(modes))
        sentence = text("site/content/guide/set-up/setups.md").split("mounts a built-in machine for", 1)[1]
        sentence = sentence.split("and the ribbon", 1)[0]
        for mode in modes:
            with self.subTest(mode=mode):
                self.assertIn(mode, sentence)

    def test_releases_page_states_the_split_point_cut(self):
        page = text("site/content/developers/releases.md")
        for words in ("split, gate, tag, merge back", "tags the gated tip of the release branch",
                      "`split/vX.Y.0`", "held until the tag exists", "commits of the cut range"):
            with self.subTest(words=words):
                self.assertIn(words, page)
        self.assertNotIn("tags the release merge commit", page)
        workflow = text(".github/workflows/cut.yml")
        self.assertIn('git tag -a "v$VERSION" -m "CamCraft $VERSION" "$tip"', workflow)
        self.assertIn('"split/v$VERSION"', workflow)


if __name__ == "__main__":
    unittest.main()

"""Run the pre-checkout source selector locally with synthetic GitHub contexts."""

from pathlib import Path
import subprocess
import tempfile
import textwrap
import unittest


WORKFLOWS = Path(__file__).resolve().parents[1] / ".github/workflows"
FLATPAK = (WORKFLOWS / "flatpak.yml").read_text()
EVENT = "1" * 40
SIGNED = "2" * 40


class FlatpakSource(unittest.TestCase):
    def select(self, caller, ref="", event=EVENT):
        # Run the actual step. No checkout or network is needed.
        self.assertIn("        id: source\n", FLATPAK, "missing pre-checkout source selection")
        step = FLATPAK.split("        id: source\n", 1)[1].split("\n      - ", 1)[0]
        script = textwrap.dedent(step.split("        run: |\n", 1)[1])
        with tempfile.TemporaryDirectory() as folder:
            output = Path(folder) / "output"
            output.touch()
            result = subprocess.run(
                ["bash", "-e", "-o", "pipefail", "-c", script],
                env={
                    "CALLER": f"owner/repo/.github/workflows/{caller}.yml@refs/heads/main",
                    "RELEASE_SHA": ref,
                    "GITHUB_REPOSITORY": "owner/repo",
                    "GITHUB_SHA": event,
                    "GITHUB_OUTPUT": str(output),
                },
                capture_output=True,
                check=False,
            )
            return result.returncode, output.read_text()

    def test_checks_follow_the_event_and_releases_follow_the_signed_commit(self):
        self.assertEqual(self.select("flatpak-check"), (0, f"sha={EVENT}\n"))
        self.assertEqual(self.select("release", SIGNED), (0, f"sha={SIGNED}\n"))

    def test_rejects_untrusted_or_malformed_commits_before_checkout(self):
        for args in [
            ("flatpak-check", SIGNED), ("flatpak-check", "", "main"),
            ("other", SIGNED), ("release", ""), ("release", "v1.0.0"),
            ("release", SIGNED[:9]), ("release", SIGNED + "\nextra=value"),
        ]:
            with self.subTest(args=args):
                self.assertEqual(self.select(*args), (1, ""))

    def test_both_jobs_build_the_same_checked_commit(self):
        self.assertIn("sha: ${{ steps.source.outputs.sha }}", FLATPAK)
        refs = [line.strip() for line in FLATPAK.splitlines() if line.startswith("          ref:")]
        self.assertEqual(refs, [
            "ref: ${{ steps.source.outputs.sha }}",
            "ref: ${{ needs.prepare.outputs.sha }}",
        ])
        release = (WORKFLOWS / "release.yml").read_text()
        self.assertIn("ref: ${{ needs.verify.outputs.sha }}", release)


if __name__ == "__main__":
    unittest.main()

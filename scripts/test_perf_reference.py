"""Regression tests for the macOS evidence parser. No GUI or toolchain needed."""

import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import perf_reference as perf


class EvidenceTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.run_dir = Path(temp.name)
        self.machine = {"cpu": "Apple M1", "refresh_hz": 60}
        self.manifest = {"machine": self.machine, "dirty": False}

    def write(self, name, data):
        (self.run_dir / name).write_text(data)

    def test_exact_fixtures(self):
        def command(*args):
            if args[0] == "swift":
                return "60"
            if args[1] == "status":
                return ""
            return "test"

        inputs = self.run_dir / "fixtures"
        with patch.object(perf, "command", command):
            perf.prepare(self.run_dir, inputs, Path(__file__), False)
        metadata = json.loads((self.run_dir / "manifest.json").read_text())
        for size in (1, 100):
            spec = metadata["fixtures"][f"open-{size}.txt"]
            self.assertEqual(spec["bytes"], size * perf.MIB)
            self.assertEqual(len(spec["sha256"]), 64)
        self.assertEqual(len(list(inputs.glob("tab-*"))), 10)
        self.assertFalse(metadata["dirty"])

    def test_series_and_units(self):
        self.write("cold.log", "Lux: first frame 145.7 ms\n")
        self.write("open-1.log", "Lux: buffer frame 30.0 ms\n")
        self.write("open-100.log", "Lux: buffer frame 700.0 ms\n")
        self.write("rss.txt", "before=51200\nafter=204800\nten=102400\nclosed=71680\n")
        self.write("plain-before.txt", "key_us=[50000]\nactive_path=x\n")
        self.write(
            "plain-after.txt",
            f"key_us={[50000] + [3000] * 10}\nkey_n=11\nactive_path=x\ndirty=1\n",
        )
        self.write("scroll-before.txt", "frame_us=[]\nscroll_y=0\n")
        self.write(
            "scroll-after.txt",
            "frame_us=[500, 300, 16001, 400, 900]\nframe_n=5\nscroll_y=40\n",
        )
        result = perf.measurements(self.run_dir, False)
        self.assertEqual(result["ten_tabs_mib"], 100)
        self.assertEqual(result["retained_mib"], 70)
        self.assertEqual(result["extra_100_ratio"], 1.5)
        self.assertEqual(result["key_p99_ms"], 3)
        self.assertEqual(result["scroll_max_ms"], 16.001)
        self.assertEqual(result["warm_100_ms"], 700)
        self.write("scroll-after.txt", "scroll_y=0\n")
        with self.assertRaisesRegex(ValueError, "scrolling"):
            perf.measurements(self.run_dir, False)

    def test_reject_incomplete_or_zero_clock(self):
        for series, count in (([0], 1), ([5], 2), ([], 0)):
            with self.assertRaises(ValueError):
                perf.samples(
                    {"key_us": "[]"}, {"key_us": str(series), "key_n": count}, "key", 1
                )
        with self.assertRaises(ValueError):
            perf.summarize([{"key_p99_ms": 1}])
        self.write("bad.log", "Lux: first frame 0 ms\n")
        with self.assertRaises(ValueError):
            perf.frame_ms(self.run_dir / "bad.log", "first")

    def test_only_calibrated_rows_gate(self):
        stats = perf.summarize(
            [
                {"key_p99_ms": key, "scroll_max_ms": frame}
                for key, frame in [(7, 14), (8, 15), (9, 16)]
            ]
        )
        self.assertEqual(stats["key_p99_ms"]["variance"], 1)
        self.assertTrue(stats["scroll_max_ms"]["within_budget"])
        self.assertFalse(stats["key_p99_ms"]["within_budget"])
        self.assertEqual(perf.evaluate(self.manifest, stats, None), [])
        calibration = {"machine": self.machine, "rows": ["scroll_max_ms"]}
        self.assertEqual(perf.evaluate(self.manifest, stats, calibration), [])
        calibration["rows"] = ["key_p99_ms"]
        self.assertEqual(
            perf.evaluate(self.manifest, stats, calibration), ["key_p99_ms"]
        )
        with self.assertRaises(ValueError):
            perf.evaluate(dict(self.manifest, dirty=True), stats, calibration)
        with self.assertRaises(ValueError):
            perf.evaluate(
                self.manifest, stats, dict(calibration, machine={"refresh_hz": 120})
            )


if __name__ == "__main__":
    unittest.main()

import importlib.util
import io
from pathlib import Path
import struct
import unittest

spec = importlib.util.spec_from_file_location("anchor", Path(__file__).parents[1] / "tools/bob_watchdog_anchor.py")
anchor = importlib.util.module_from_spec(spec)
spec.loader.exec_module(anchor)


def record(direction, ms, body):
    return struct.pack("<BII", direction, ms, len(body)) + body


class WatchdogAnchorTests(unittest.TestCase):
    def test_partner_precedes_attacks_for_early_and_late_login(self):
        for ms in (6, 6181):
            pose = b"\x08" + bytes(33)
            relative = pose[:-1] + b"\x01"
            trace = b"BOBTRACE\x01\x00" + record(1, 0, pose) + record(0, 1, relative) + record(0, ms, pose)
            partner = anchor.sparring_time(io.BytesIO(trace))
            self.assertEqual(partner, ms + 100)
            self.assertLess(partner, ms + 15 * 50)

    def test_missing_or_damaged_pose_fails_closed(self):
        for trace in (b"", b"BOBTRACE\x01\x00", b"BOBTRACE\x01\x00\x00", b"BOBTRACE\x01\x00" + struct.pack("<BII", 0, 1, 99) + b"\x08"):
            with self.assertRaises(ValueError):
                anchor.sparring_time(io.BytesIO(trace))

#!/usr/bin/env python3
"""Place the local sparring partner after the trace's initial absolute pose.

Watchdog attacks start at movement tick 15. A fixed wall-clock crowd time can
spawn the partner before the trace supplies its location, or after all attacks.
"""
import struct
import sys


def sparring_time(stream):
    if stream.read(10) != b"BOBTRACE\x01\x00":
        raise ValueError("not a version 1 Bob Client trace")
    while header := stream.read(9):
        if len(header) != 9:
            raise ValueError("truncated trace record")
        direction, milliseconds, length = struct.unpack("<BII", header)
        if direction > 1 or not 0 < length <= 4 << 20:
            raise ValueError("invalid trace record")
        body = stream.read(length)
        if len(body) != length:
            raise ValueError("truncated trace body")
        if direction == 0 and len(body) >= 34 and body[0] == 0x08 and body[33] & 7 == 0:
            return milliseconds + 100
    raise ValueError("trace has no absolute player pose")


if __name__ == "__main__":
    with open(sys.argv[1], "rb") as trace:
        print(sparring_time(trace))

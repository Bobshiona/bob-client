#!/usr/bin/env python3
"""Create and verify a Bob Client app ZIP from a built Apple Silicon binary."""
import argparse
import hashlib
import platform
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def run(*command):
    subprocess.run(command, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=ROOT / "target/release/horizon-189-client")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument(
        "--identity", default="-",
        help="Developer ID Application identity, or '-' for local test signing",
    )
    options = parser.parse_args()
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        parser.error("run the packager on an Apple Silicon Mac")
    binary = options.binary.resolve(strict=True)
    output = options.out.resolve()
    if output.suffix.lower() != ".zip" or output.exists():
        parser.error("--out must name a new ZIP file")
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".bob-package-", dir=output.parent) as scratch:
        staging = Path(scratch)
        bundle = staging / "Bob Client.app"
        archive = staging / "Bob Client.zip"
        run(binary, "--stage-app", bundle)
        run("/usr/bin/plutil", "-lint", bundle / "Contents/Info.plist")
        signing_options = [] if options.identity == "-" else ["--options", "runtime", "--timestamp"]
        run("/usr/bin/codesign", "--force", "--sign", options.identity, *signing_options, bundle)
        run("/usr/bin/ditto", "-c", "-k", "--keepParent", bundle, archive)
        unpacked = staging / "unpacked"
        run("/usr/bin/ditto", "-x", "-k", archive, unpacked)
        restored = unpacked / bundle.name
        run("/usr/bin/codesign", "--verify", "--strict", restored)
        run(restored / "Contents/MacOS/horizon-189", "--help")
        with archive.open("rb") as file:
            digest = hashlib.file_digest(file, "sha256").hexdigest()
        # Publish the finished archive without overwriting another process's file.
        output.hardlink_to(archive)
    print(f"{digest}  {output}")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Write the nightly macOS bundle's Info.plist from the stable template.

The nightly identity is distinct from the stable one: the package and
bundle id end in `.nightly` (the window and AUMID end in `.nightly-v1`).
"""
import sys

IDENTIFIER = "sankasi-draw.nightly"


def main(argv):
    if len(argv) != 3:
        print(f"usage: {argv[0]} <template> <output>", file=sys.stderr)
        return 2
    template = open(argv[1], encoding="utf-8").read()
    open(argv[2], "w", encoding="utf-8").write(template.replace("@IDENTIFIER@", IDENTIFIER))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))

#!/usr/bin/env python3
"""Align a DOCS export without changing any used kind's environment meanings.

Implements (alg:practice:nrz-registry-renewal); this is a text-only renewal tool,
not part of the compilation entry. Refuse before writing on any disagreement.
"""

import argparse
import json
from pathlib import Path
import re
import tomllib


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("export", type=Path)
    parser.add_argument("commit", help="full selected nrz commit")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    raw = args.export.read_text()
    exported = tomllib.loads(raw)
    local = tomllib.loads((root / ".linter/environments.toml").read_text())
    if not re.fullmatch(r"[0-9a-f]{40}", args.commit):
        parser.error("a full source commit is required")
    if exported["source"] != {"owner": "DOCS", "commit": args.commit}:
        parser.error("source identity does not match DOCS at the selected commit")
    kinds = exported["kinds"]
    used = {row["kind"] for row in exported["labels"]}
    for kind in sorted(used):
        source_names = {
            row["environment"]
            for row in kinds["environments"] + kinds["extensions"]
            if row["kind"] == kind
        }
        local_names = {
            row["environment"]
            for row in local["environments"] + local["extensions"]
            if row["kind"] == kind
        }
        if not source_names or source_names != local_names:
            parser.error(f"kind {kind}: source {sorted(source_names)} != local {sorted(local_names)}")
    aligned = [
        "[kinds]",
        "# Aligned to pn-numerics' local relation, not the raw nrz relation.",
        "# See CONTRIBUTING.md, dec:practice:nrz-aligned-import.",
    ]
    for key in ("environments", "extensions"):
        aligned.append(f"{key} = [")
        for row in local[key]:
            aligned.append(
                "  { environment = " + json.dumps(row["environment"])
                + ", kind = " + json.dumps(row["kind"]) + " },"
            )
        aligned.append("]")
    aligned.append("reserved = " + json.dumps(local["reserved_kinds"]))
    aligned.append("reserved_extensions = " + json.dumps(local["reserved_extensions"]))
    prefix, separator, _ = raw.partition("[kinds]")
    if not separator:
        parser.error("missing kinds section")
    result = prefix + "\n".join(aligned) + "\n"
    checked = tomllib.loads(result)
    if checked["labels"] != exported["labels"]:
        parser.error("alignment changed label rows")
    if checked["source"] != exported["source"]:
        parser.error("alignment changed source identity")
    args.output.write_text(result)
    print(json.dumps({"commit": args.commit, "labels": len(exported["labels"]),
                      "used_kinds": sorted(used), "kinds_checked": len(used),
                      "all_environment_names_equal": True}))


if __name__ == "__main__":
    main()

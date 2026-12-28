#!/usr/bin/env python3
"""Static check that every pallet extrinsic authenticates its origin.

Parses each ``#[pallet::call_index(...)]`` function in ``pallets/*/src/lib.rs``
and fails when its body contains no origin guard (``ensure_signed``,
``ensure_root``, ``ensure_none``, ``ensure_origin``, or
``ensure_signed_or_root``). This is a cheap supplement to review and mutation
testing for the "missing access check" defect class.
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PALLETS_GLOB = "pallets/*/src/lib.rs"

CALL_INDEX_RE = re.compile(r"#\[pallet::call_index\(\s*(\d+)\s*\)\]")
GUARD_RE = re.compile(
    r"\b(?:ensure_signed|ensure_root|ensure_none|ensure_origin|ensure_signed_or_root)\b"
)
PUB_FN_RE = re.compile(r"\bpub\s+fn\s+(\w+)")


def strip_comments_and_strings(source: str) -> str:
    """Remove comments and string/char literal contents so brace matching is safe."""
    out: list[str] = []
    i = 0
    length = len(source)
    while i < length:
        if source.startswith("//", i):
            newline = source.find("\n", i)
            i = length if newline == -1 else newline
        elif source.startswith("/*", i):
            depth = 1
            i += 2
            while i < length and depth:
                if source.startswith("/*", i):
                    depth += 1
                    i += 2
                elif source.startswith("*/", i):
                    depth -= 1
                    i += 2
                else:
                    i += 1
            out.append(" ")
        elif source[i] == '"' or (source[i] == "b" and i + 1 < length and source[i + 1] == '"'):
            i += 2 if source[i] == "b" else 1
            while i < length:
                if source[i] == "\\":
                    i += 2
                    continue
                if source[i] == '"':
                    i += 1
                    break
                i += 1
            out.append(" ")
        elif source[i] == "'":
            char_literal = re.match(r"'(?:\\.|[^'\\])'", source[i:])
            if char_literal:
                i += char_literal.end()
                out.append(" ")
            else:
                out.append(source[i])
                i += 1
        else:
            out.append(source[i])
            i += 1
    return "".join(out)


def find_matching_brace(text: str, open_index: int) -> int:
    depth = 0
    for index in range(open_index, len(text)):
        if text[index] == "{":
            depth += 1
        elif text[index] == "}":
            depth -= 1
            if depth == 0:
                return index
    return -1


def check_file(path: pathlib.Path) -> list[str]:
    cleaned = strip_comments_and_strings(path.read_text(encoding="utf-8"))
    matches = list(CALL_INDEX_RE.finditer(cleaned))
    problems: list[str] = []

    for position, match in enumerate(matches):
        chunk_end = matches[position + 1].start() if position + 1 < len(matches) else len(cleaned)
        chunk = cleaned[match.end() : chunk_end]
        fn_match = PUB_FN_RE.search(chunk)
        if not fn_match:
            problems.append(f"{path}: call_index({match.group(1)}) has no pub fn")
            continue

        brace = chunk.find("{", fn_match.end())
        if brace == -1:
            problems.append(f"{path}: call_index({match.group(1)}) has no function body")
            continue
        body_end = find_matching_brace(chunk, brace)
        if body_end == -1:
            problems.append(f"{path}: call_index({match.group(1)}) has unbalanced braces")
            continue

        signature = chunk[fn_match.start() : brace]
        body = chunk[brace : body_end + 1]
        name = fn_match.group(1)
        line_number = cleaned.count("\n", 0, match.start()) + 1

        if "OriginFor" not in signature:
            problems.append(
                f"{path}:{line_number}: extrinsic `{name}` has no origin parameter"
            )
        if not GUARD_RE.search(body):
            problems.append(
                f"{path}:{line_number}: extrinsic `{name}` has no origin guard"
            )

    return problems


def main() -> int:
    all_problems: list[str] = []
    files = sorted(ROOT.glob(PALLETS_GLOB))
    if not files:
        print(f"No pallet lib.rs files found under {ROOT}", file=sys.stderr)
        return 1

    for path in files:
        all_problems.extend(check_file(path))

    if all_problems:
        print("Extrinsic origin guard check FAILED:")
        for problem in all_problems:
            print(f"  - {problem}")
        return 1

    print(f"Extrinsic origin guard check passed ({len(files)} pallets).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

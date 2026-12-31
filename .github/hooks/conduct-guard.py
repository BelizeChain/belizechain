#!/usr/bin/env python3
"""Stop-hook conduct guard for BelizeChain agent sessions.

Blocks the end of a turn when the final assistant message *announces* work
without having called a tool. A blocked stop forces another turn, so the
promised action has to actually run instead of the turn ending in silence.

Why this exists: instructions alone failed three times in one session on
2026-12-12. Guidance is non-deterministic; this hook is deterministic.

Supports both Local `Stop` and native Copilot `agentStop` events. Local
receives snake_case input and nested `hookSpecificOutput` decisions. Copilot
receives camelCase input and top-level decisions. See README.md for the
complete contracts and runtime verification requirements.

Always exits 0. A non-zero exit is collected as a blocking reason and would
loop the turn, so nothing in here is allowed to raise.
"""

import json
import os
import re
import sys
from typing import Any

LOG_PATH = "/tmp/conduct-guard.log"

# Last paragraph opens by announcing imminent action.
ANNOUNCE_PREFIX = re.compile(
    r"^(?:"
    r"let me(?!\s+know)"
    r"|i'?ll\b"
    r"|i will\b"
    r"|now,?\s+(?:let me|i'?ll|i will|running|reading|checking|opening)"
    r"|next,?\s+i'?ll\b"
    r"|first,?\s+i'?ll\b"
    r"|going to\b"
    r"|about to\b"
    r"|(?:i'?m\s+)?still running\b"
    r"|meanwhile\b"
    r"|one moment\b"
    r"|hold on\b"
    r"|give me a (?:moment|second|minute)\b"
    r")",
    re.IGNORECASE,
)

# In-flight verb followed by "now" anywhere in the last paragraph.
IN_FLIGHT = re.compile(
    r"\b(?:reading|checking|reviewing|opening|fetching|running|searching|loading"
    r"|scanning|examining|inspecting|pulling|querying|drafting|updating|editing"
    r"|writing|compiling|building|testing|deploying|installing)\b[^.\n]{0,80}\bnow\b",
    re.IGNORECASE,
)

BLOCK_REASON = (
    "Conduct violation, enforced by .github/hooks/conduct-guard.py: your last "
    "message announced work but contained no tool call, so the turn would have "
    "ended and nothing would have run. Do that work now with an actual tool "
    "call, then report only what the tool returned. Do not restate this rule "
    "to the user and do not ask for permission you already have."
)


def _log(entry: dict[str, Any]) -> None:
    try:
        with open(LOG_PATH, "a", encoding="utf-8") as handle:
            handle.write(json.dumps(entry) + "\n")
    except OSError:
        pass
def _read_rows(transcript_path: str) -> list[dict[str, Any]]:
    rows: list[dict[str, Any]] = []
    try:
        with open(transcript_path, encoding="utf-8", errors="replace") as handle:
            for line in handle:
                line = line.strip()
                if not line:
                    continue
                try:
                    rows.append(json.loads(line))
                except json.JSONDecodeError:
                    continue
    except OSError:
        pass
    return rows


def _tail_outside_code_fence(text: str) -> str:
    """Last non-empty line that is not inside a ``` fenced block."""
    lines = text.rstrip().splitlines()
    if sum(1 for line in lines if line.lstrip().startswith("```")) % 2 == 1:
        # Unterminated fence: everything after the opening fence is code.
        for index in range(len(lines) - 1, -1, -1):
            if lines[index].lstrip().startswith("```"):
                lines = lines[:index]
                break
    for line in reversed(lines):
        if line.strip():
            return line.strip()
    return ""


def _strip_code_fences(text: str) -> str:
    """Drop ``` fenced blocks so code inside them is never read as prose."""
    kept: list[str] = []
    inside = False
    for line in text.splitlines():
        if line.lstrip().startswith("```"):
            inside = not inside
            continue
        if not inside:
            kept.append(line)
    return "\n".join(kept)


def _last_paragraph(text: str) -> str:
    paragraphs = [block.strip() for block in re.split(r"\n\s*\n", text) if block.strip()]
    return paragraphs[-1] if paragraphs else ""


def _announces_without_acting(text: str) -> str | None:
    """Return a short evidence string when the message only promises action."""
    if not text.strip():
        return None

    tail = _tail_outside_code_fence(text)
    if tail.endswith(":") and not tail.endswith("::"):
        return f"message ends with ':' after no tool call -> {tail[-80:]!r}"

    paragraph = _last_paragraph(_strip_code_fences(text))
    if not paragraph:
        return None
    if ANNOUNCE_PREFIX.match(paragraph):
        return f"paragraph opens with an announcement -> {paragraph[:80]!r}"
    if IN_FLIGHT.search(paragraph):
        return f"paragraph claims in-flight work -> {paragraph[:80]!r}"
    return None


def _evaluate(rows: list[dict[str, Any]]) -> tuple[str | None, str]:
    """Return (evidence, last assistant text). evidence is None when clean."""
    last_message: dict[str, Any] | None = None
    for row in reversed(rows):
        if row.get("type") == "assistant.message":
            last_message = row.get("data") or {}
            break

    if last_message is None:
        return None, ""

    if last_message.get("toolRequests"):
        return None, ""

    content = last_message.get("content")
    if not isinstance(content, str):
        return None, ""
    return _announces_without_acting(content), content


def _emit(payload: dict[str, Any]) -> None:
    json.dump(payload, sys.stdout)


def main() -> int:
    raw = sys.stdin.read()
    try:
        payload = json.loads(raw) if raw.strip() else {}
    except json.JSONDecodeError:
        payload = {}

    event = payload.get("hook_event_name") or payload.get("hookEventName")
    is_native_stop = event == "agentStop" or (
        "hook_event_name" not in payload
        and "hookEventName" not in payload
        and "transcriptPath" in payload
    )
    if event not in (None, "Stop", "agentStop"):
        _emit({})
        return 0

    # `cwd` identifies which config fired: repo hooks carry the repo path,
    # user-level hooks (~/.copilot/hooks) carry none. Kept for verification.
    origin = {"event": "Stop", "cwd": payload.get("cwd") or "<user-level>"}

    if payload.get("stop_hook_active") or payload.get("stopHookActive"):
        # Already forced one continuation this turn; never loop.
        _log({**origin, "decision": "allow", "why": "stop_hook_active"})
        _emit({})
        return 0

    transcript = payload.get("transcript_path") or payload.get("transcriptPath")
    if not isinstance(transcript, str) or not os.path.exists(transcript):
        _log({**origin, "decision": "allow", "why": "no transcript"})
        _emit({})
        return 0

    evidence, _ = _evaluate(_read_rows(transcript))
    if evidence is None:
        _log({**origin, "decision": "allow", "transcript": transcript})
        _emit({})
        return 0

    _log({**origin, "decision": "block", "evidence": evidence, "transcript": transcript})
    decision = {"decision": "block", "reason": f"{BLOCK_REASON} Detected: {evidence}"}
    if is_native_stop:
        _emit(decision)
    else:
        _emit({"hookSpecificOutput": {"hookEventName": "Stop", **decision}})
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception:  # never fail closed on Stop: an error blocks the turn
        sys.exit(0)

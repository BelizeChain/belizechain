#!/usr/bin/env python3
"""SessionStart hook: inject the enforced conduct rules into every new session.

Why a hook and not another instruction file: on 2026-12-12 the same promise-
without-a-tool-call defect recurred three times in one hour *after* the rule had
been written into 18 instruction files. Instructions are guidance; this is a
deterministic injection plus the Stop-hook enforcement in conduct-guard.py.

Supports Local `SessionStart` and native Copilot `sessionStart`. The former
uses nested `hookSpecificOutput.additionalContext`; the latter uses top-level
`additionalContext`. See README.md for the complete contracts.

Keep the text short: it is re-injected into every new conversation and competes
for context with the task. It points at the canonical rules rather than
restating them, because a restated value drifts (see ECOSYSTEM_STATE.md rule).
"""

import json
import sys

CONDUCT_CONTEXT = "\n".join(
    [
        "BELIZECHAIN CONDUCT — enforced by .github/hooks, not a suggestion.",
        "1. Tool call first. Never end a turn on a promise ('reading now', 'let me check'). "
        "A Stop hook blocks such turns and forces the real call.",
        "2. Answer the literal question in the first sentence. No preamble, no status report, "
        "no question back.",
        "3. Never claim to have seen an image without running OCR. If OCR is inconclusive, say so.",
        "4. State facts only from evidence verified this turn. 'Not verified' beats a guess.",
        "5. Report anything wrong, risky, or improvable that you notice — unprompted, with a "
        "severity label, even when it is out of scope. Never silently fix it.",
        "6. Approval gates hold: read before write, and never create a billable resource "
        "without explicit permission.",
        "Canonical rules: ~/.config/Code/User/prompts/universal-agent-rules.instructions.md",
        "",
        "PROJECT MEMORY — 71 files at /memories/repo/ are NOT auto-loaded; you see filenames "
        "only. Read /memories/repo/INDEX.md before any Ceiba deploy, hook edit, linter run, "
        "gem/UI change, or audit — it maps each file to the trigger that should make you open "
        "it. Using a stale memory as fact is worse than having none: each file carries a date, "
        "and ECOSYSTEM_STATE.md wins for live values.",
    ]
)


def main() -> int:
    # Select the documented Copilot response shape by event name while
    # preserving the legacy Local response for existing PascalCase hooks.
    raw = sys.stdin.read()
    try:
        payload = json.loads(raw) if raw.strip() else {}
    except json.JSONDecodeError:
        payload = {}

    event = payload.get("hook_event_name") or payload.get("hookEventName")
    is_native_session = event == "sessionStart" or (
        "session_id" not in payload and "sessionId" in payload
    )
    if is_native_session:
        response = {"additionalContext": CONDUCT_CONTEXT}
    else:
        response = {
            "hookSpecificOutput": {
                "hookEventName": "SessionStart",
                "additionalContext": CONDUCT_CONTEXT,
            }
        }
    json.dump(response, sys.stdout)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception:  # never fail closed on SessionStart
        sys.exit(0)

#!/usr/bin/env python3

import json
import re
import sys
from typing import Any


HIGH_IMPACT_PATTERNS = [
    r"\bsudo\b",
    r"\bsystemctl\b",
    r"\bservice\b",
    r"\bdocker\s+compose\s+(up|down|restart|stop|rm)\b",
    r"\bdocker\s+(restart|stop|rm|run)\b",
    r"\bshutdown\b",
    r"\breboot\b",
    r"\bpoweroff\b",
    r"\bmkfs\b",
    r"\bmount\b",
    r"\bumount\b",
    r"\brm\s+-rf\b",
    r"\bmv\b.+/data/chain",
    r"\btar\b.+/data/chain",
    r"\bssh\b.+(100\.119\.97\.38|10\.0\.0\.19|ceiba)",
]

RISK_MESSAGE = (
    "High-impact BelizeChain ops action detected. Before proceeding, state the target host or repo, "
    "blast radius, rollback path, and the preflight checks you will use to verify safety."
)


def _load_payload() -> dict[str, Any]:
    raw = sys.stdin.read().strip()
    if not raw:
        return {}
    try:
        return json.loads(raw)
    except json.JSONDecodeError:
        return {}


def _extract_tool_name(payload: dict[str, Any]) -> str:
    for key in ("tool_name", "toolName", "tool"):
        value = payload.get(key)
        if isinstance(value, str):
            return value
    tool_input = payload.get("toolInput")
    if isinstance(tool_input, dict):
        name = tool_input.get("tool_name") or tool_input.get("toolName")
        if isinstance(name, str):
            return name
    return ""


def _collect_strings(value: Any, depth: int = 0) -> list[str]:
    """Flatten the string leaves of a tool input, one nesting level deep."""
    if isinstance(value, str):
        return [value]
    if depth >= 2:
        return []
    if isinstance(value, list):
        return [item for entry in value for item in _collect_strings(entry, depth + 1)]
    if isinstance(value, dict):
        return [item for entry in value.values() for item in _collect_strings(entry, depth + 1)]
    return []


def _extract_command(payload: dict[str, Any]) -> str:
    """Return every string the tool was invoked with, for pattern matching.

    VS Code Copilot sends snake_case `tool_input`; the Copilot CLI and older
    payload shapes used camelCase variants. All of them are read here: reading
    only the camelCase keys is what silently disabled this guard until the
    payload format was measured (2026-12-12).
    """
    direct_candidates: list[str] = []
    for key in ("command", "input", "arguments", "tool_input", "toolInput"):
        direct_candidates.extend(_collect_strings(payload.get(key)))

    for container_key in ("toolArguments", "parameters"):
        direct_candidates.extend(_collect_strings(payload.get(container_key)))

    return "\n".join(direct_candidates)


def _is_high_impact(command_text: str) -> bool:
    lowered = command_text.lower()
    return any(re.search(pattern, lowered) for pattern in HIGH_IMPACT_PATTERNS)


def _allow() -> None:
    json.dump(
        {
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "allow"
            }
        },
        sys.stdout,
    )


def _ask(reason: str) -> None:
    json.dump(
        {
            "systemMessage": reason,
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "ask",
                "permissionDecisionReason": reason,
            },
        },
        sys.stdout,
    )


def main() -> int:
    payload = _load_payload()
    tool_name = _extract_tool_name(payload)
    command_text = _extract_command(payload)

    if tool_name and tool_name not in {"run_in_terminal", "execute"}:
        _allow()
        return 0

    if command_text and _is_high_impact(command_text):
        _ask(RISK_MESSAGE)
        return 0

    _allow()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
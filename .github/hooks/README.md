# Agent hooks — enforced behaviour

Three hooks live here. Two of them exist because **instruction files failed**: on
2026-12-12 the same defect (a message announcing work with no tool call) recurred
three times in one hour *after* the rule had been written into 18 instruction files.
Instructions are guidance; hooks are deterministic.

| File | Event | Purpose |
|---|---|---|
| `belizechain-ops-guard.json` / `.py` | `preToolUse` | Ask before high-impact Ceiba ops (`sudo`, `systemctl`, `docker compose up/down`, `rm -rf`, `ssh` to Ceiba). |
| `conduct-guard.json` / `.py` | `Stop` | Refuse to end a turn whose last assistant message promises action but called no tool. |
| `conduct-rules.json` / `.py` | `SessionStart` | Inject the six conduct rules into every new conversation. |

Duplicate these into **no other repo**. One hook file is expanded once per workspace
folder, so a copy in all 8 repos means 8 Python processes per event (measured: one
config produced `Executing 8 hook(s)`). The machine-wide copy lives at
`~/.copilot/hooks/agent-conduct.json` and covers single-repo windows.

## The contract, measured — not read from the docs

Taken from the installed extension
(`extensions/copilot/dist/extension.js`) and confirmed in
`~/Library/Application Support/Code/logs/<ts>/window1/exthost/GitHub.copilot-chat/GitHub Copilot Chat Hooks.log`
(Linux: `~/.config/Code/logs/…`).

**Input is snake_case.** `hook_event_name`, `session_id`, `transcript_path`,
`stop_hook_active`, `tool_name`, `tool_input`, `tool_use_id`, `cwd`.

**Output is parsed per event, and the field names are not the documented ones:**

```jsonc
// Stop — executeStopHook reads ONLY hookSpecificOutput.decision
{"hookSpecificOutput": {"hookEventName": "Stop", "decision": "block", "reason": "…"}}

// preToolUse
{"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "allow|ask|deny",
                        "permissionDecisionReason": "…"}}

// SessionStart — additionalContext is the only field read
{"hookSpecificOutput": {"hookEventName": "SessionStart", "additionalContext": "…"}}
```

A top-level `decision` is **silently ignored** — the turn ends normally and the guard
looks like it is working. This is the failure mode to check first.

Config is read **at request start**: a hook file created mid-turn does not run until
the next user message.

A non-zero exit from `Stop` is collected as a **blocking reason**, so a crashing Stop
hook forces a continuation forever. Every hook here catches everything and exits 0.

## Dead guard, twice — the pattern to watch

`belizechain-ops-guard.py` has now been silently disabled twice, both times because it
was verified against a payload shape that never occurs:

| Date | Defect | How the test hid it |
|---|---|---|
| 2026-10-14 | `ssh` matched only against hosts retired on 2026-10-07 | Test piped `{"command": "ssh …"}` — a top-level `command` the real payload does not have, so the test could not expose the host list. |
| 2026-12-12 | `_extract_command` read `toolInput`/`toolArguments`/`parameters`; the real key is **`tool_input`** | Same impossible payload: the test used a top-level `command`, which the extractor *did* read. In production the command list was always `""`, so `_is_high_impact` never ran and the guard returned `allow` for every command, including `sudo docker compose down`. |

**Rule:** test a hook with a payload captured from the hook log, never with a hand-written
one. A guard tested against an invented payload is a guard that was never tested.

## Verifying it is alive

```bash
# Every Stop decision, with the config that made it
tail -5 /tmp/conduct-guard.log
# cwd "<user-level>" → the ~/.copilot/hooks copy fired
# cwd /…/belizechain → the repo copy fired
```

Hook execution itself is logged by VS Code in the `GitHub Copilot Chat Hooks` output
channel and at `~/.config/Code/logs/<ts>/window1/exthost/GitHub.copilot-chat/`.

## Editing these files

- Run `python3 -B` — a bare `python3` writes `__pycache__/` into the repo.
- `-B` is already in every `*.json` here; keep it.
- After any change, re-run the unit tests that ship with the scripts' detection
  functions (they are pure functions on purpose) and re-check with a captured payload.
- `Stop` must never raise. `preToolUse` command hooks are **fail-closed**: an exit code
  other than 0 denies the tool call.

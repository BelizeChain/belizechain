# Agent hooks — enforced behaviour

Three mechanisms live here, each with Local and Copilot entrypoints. Two exist
because **instruction files failed**: on 2026-12-12 the same defect (a message
announcing work with no tool call) recurred
three times in one hour *after* the rule had been written into 18 instruction files.
Instructions are guidance; the hook scripts apply deterministic checks when invoked
with the required event data.

| File | Event | Purpose |
|---|---|---|
| `belizechain-ops-guard.json` / `.py` | `preToolUse` | Ask before high-impact Ceiba ops (`sudo`, `systemctl`, `docker compose up/down`, `rm -rf`, `ssh` to Ceiba). |
| `conduct-guard.json` / `.py` | `Stop` | Refuse to end a turn whose last assistant message promises action but called no tool. |
| `conduct-rules.json` / `.py` | `SessionStart` | Inject the six conduct rules into every new conversation. |

**Copilot has one active registration per mechanism:** the user-level
`~/.copilot/hooks/agent-conduct.json` points to the canonical scripts here for
`sessionStart`, `agentStop`, and `preToolUse`. There are no repository `copilot-*.json`
files: Copilot combines matching sources, so duplicate registrations would run the same
mechanism repeatedly.

**Local remains active during migration.** Its PascalCase registrations are retained:
the current session's logs prove Local `SessionStart` and `PreToolUse` execution, not
native Copilot execution. Copilot and Local have separate hook runtimes; removing the
Local registrations would create a protection gap before the session target changes.

The Python scripts still support Local responses during transition. They identify
native Copilot payloads from the documented `sessionId`/`transcriptPath` fields,
even without an event-name property. `test_hooks.py` checks both contracts and
those exact native shapes.

Keep the conduct hooks in this repo only. The ops guard must remain
byte-identical across all eight repos. Local expands a hook once per workspace
folder, so duplicating conduct hooks means repeated processes per event.

## Local and Copilot contracts

The legacy Local harness uses PascalCase events and snake_case payloads. Its
responses use `hookSpecificOutput` for decisions and context. Copilot uses native
camelCase events and top-level decisions. The scripts handle both; do not delete
one response shape to "simplify" the other.

```jsonc
// Local Stop
{"hookSpecificOutput": {"hookEventName": "Stop", "decision": "block", "reason": "…"}}
// Copilot agentStop
{"decision": "block", "reason": "…"}

// Local PreToolUse
{"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "ask"}}
// Copilot preToolUse
{"permissionDecision": "ask"}

// Local SessionStart
{"hookSpecificOutput": {"hookEventName": "SessionStart", "additionalContext": "…"}}
// Copilot sessionStart
{"additionalContext": "…"}
```

Native Copilot `preToolUse` sends `toolName` and `toolArgs`; the ops guard checks
`run_in_terminal`, `execute`, `bash`, `Bash`, and `powershell` as terminal tools.
`sessionStart` is the supported event for command-file `additionalContext`;
`userPromptSubmitted` is not.

Local is deprecated upstream, with removal planned for February 2027. Start a
fresh session after changing hook sources, and verify the selected harness in
Agent Customizations → Hooks. A unit-tested response is not proof that the
runtime invoked the hook. The Local runtime reads configuration at request start.
Stop hooks must always exit 0; an error can force repeated continuations.

**Measured runtime boundary:** this session's Local `Stop` payload has no transcript
path, so the guard exits with no decision. Actual stop blocking and Copilot transcript
parsing are NOT verified. `preToolUse` invocation and its `allow` response are observed;
no actual high-impact command has been used to prove the interactive `ask` path.

Official references:
https://code.visualstudio.com/docs/agent-customization/hooks
https://docs.github.com/en/copilot/reference/hooks-reference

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

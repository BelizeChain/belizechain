"""Regression tests for Local and Copilot hook contracts (Python stdlib only)."""

import importlib.util
import json
import os
from pathlib import Path
import tempfile
import unittest

HOOK_DIR = Path(__file__).resolve().parent


def load_hook(name):
    spec = importlib.util.spec_from_file_location(name, HOOK_DIR / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def write_transcript(rows):
    handle = tempfile.NamedTemporaryFile(mode="w", suffix=".jsonl", delete=False)
    with handle:
        for row in rows:
            handle.write(json.dumps(row) + "\n")
    return handle.name


class HookContractTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.guard = load_hook("conduct-guard")
        cls.rules = load_hook("conduct-rules")
        cls.ops = load_hook("belizechain-ops-guard")

    def emit(self, module, payload):
        stdout = tempfile.TemporaryFile(mode="w+")
        stdin = tempfile.TemporaryFile(mode="w+")
        stdin.write(json.dumps(payload))
        stdin.seek(0)
        old_stdin, old_stdout = module.sys.stdin, module.sys.stdout
        module.sys.stdin, module.sys.stdout = stdin, stdout
        try:
            module.main()
        finally:
            module.sys.stdin, module.sys.stdout = old_stdin, old_stdout
            stdin.close()
        stdout.seek(0)
        result = json.load(stdout)
        stdout.close()
        return result

    def assistant_row(self, content, tools=None):
        data = {"content": content}
        if tools is not None:
            data["toolRequests"] = tools
        return {"type": "assistant.message", "data": data}

    def test_legacy_stop_blocks_and_allows_expected_messages(self):
        violations = [
            "Reading it now:",
            "Let me check that.",
            "I'll run the tests.",
            "Now, I'll inspect the file.",
            "Checking the file now.",
            "One moment.",
            "I'm still running the build.",
            "About to edit the config.",
        ]
        for message in violations:
            with self.subTest(message=message):
                self.assertIsNotNone(self.guard._announces_without_acting(message))

        allowed = [
            "Done. The tests pass.",
            "Let me know what you prefer.",
            "```python\nprint('example:')\n```",
            "No issue was found; live enforcement is not verified.",
            "| Check | Result |\n| --- | --- |\n| Tests | Pass |",
        ]
        for message in allowed:
            with self.subTest(message=message):
                self.assertIsNone(self.guard._announces_without_acting(message))

    def test_stop_emits_each_harness_contract(self):
        transcript = write_transcript([self.assistant_row("I'll inspect that.")])
        self.addCleanup(os.unlink, transcript)
        for event, copilot in [("Stop", False), ("agentStop", True)]:
            with self.subTest(event=event):
                payload = {
                    "hook_event_name": event,
                    "transcriptPath": transcript,
                    "stop_hook_active": False,
                }
                if event == "Stop":
                    payload["transcript_path"] = transcript
                result = self.emit(self.guard, payload)
                decision = result if copilot else result["hookSpecificOutput"]
                self.assertEqual(decision["decision"], "block")
                self.assertTrue(decision["reason"])

    def test_stop_allows_tool_calls_and_continuation(self):
        transcript = write_transcript([
            self.assistant_row("I'll inspect that.", [{"name": "read_file"}])
        ])
        self.addCleanup(os.unlink, transcript)
        for payload in [
            {"hook_event_name": "Stop", "transcript_path": transcript},
            {"hook_event_name": "Stop", "transcript_path": transcript, "stop_hook_active": True},
            {"hook_event_name": "agentStop", "transcriptPath": "/not/present.jsonl"},
        ]:
            with self.subTest(payload=payload):
                self.assertEqual(self.emit(self.guard, payload), {})

    def test_native_stop_without_event_name_uses_copilot_contract(self):
        transcript = write_transcript([self.assistant_row("I'll inspect that.")])
        self.addCleanup(os.unlink, transcript)
        result = self.emit(self.guard, {
            "sessionId": "test-session",
            "timestamp": 0,
            "cwd": "/test",
            "transcriptPath": transcript,
            "stopReason": "end_turn",
            "stop_hook_active": False,
        })
        self.assertEqual(result["decision"], "block")
        self.assertNotIn("hookSpecificOutput", result)

    def test_session_start_emits_each_harness_contract(self):
        legacy = self.emit(self.rules, {"hook_event_name": "SessionStart"})
        copilot = self.emit(self.rules, {"hookEventName": "sessionStart"})
        context = copilot["additionalContext"]
        self.assertIn("BELIZECHAIN CONDUCT", context)
        self.assertEqual(legacy["hookSpecificOutput"]["additionalContext"], context)

    def test_native_session_without_event_name_uses_copilot_contract(self):
        result = self.emit(self.rules, {
            "sessionId": "test-session",
            "timestamp": 0,
            "cwd": "/test",
            "source": "startup",
        })
        self.assertIn("BELIZECHAIN CONDUCT", result["additionalContext"])
        self.assertNotIn("hookSpecificOutput", result)

    def test_ops_reads_copilot_tool_args(self):
        payload = {
            "hookEventName": "preToolUse",
            "toolName": "bash",
            "toolArgs": {"command": "sudo docker compose down"},
        }
        result = self.emit(self.ops, payload)
        self.assertEqual(result["permissionDecision"], "ask")
        self.assertNotIn("hookSpecificOutput", result)

    def test_ops_preserves_legacy_contract(self):
        payload = {
            "hook_event_name": "PreToolUse",
            "tool_name": "run_in_terminal",
            "tool_input": {"command": "sudo docker compose down"},
        }
        result = self.emit(self.ops, payload)
        self.assertEqual(result["hookSpecificOutput"]["permissionDecision"], "ask")
        self.assertNotIn("permissionDecision", result)

    def test_ops_does_not_bypass_other_terminal_names(self):
        for name in ["bash", "Bash", "execute", "run_in_terminal", "powershell"]:
            with self.subTest(name=name):
                payload = {
                    "hookEventName": "preToolUse",
                    "toolName": name,
                    "toolArgs": {"command": "sudo true"},
                }
                self.assertEqual(self.emit(self.ops, payload)["permissionDecision"], "ask")

    def test_ops_allows_read_only_and_non_terminal_tools(self):
        payloads = [
            {
                "hookEventName": "preToolUse",
                "toolName": "bash",
                "toolArgs": {"command": "git status --short"},
            },
            {
                "hookEventName": "preToolUse",
                "toolName": "view",
                "toolArgs": {"path": "sudo"},
            },
        ]
        for payload in payloads:
            with self.subTest(payload=payload):
                self.assertEqual(self.emit(self.ops, payload)["permissionDecision"], "allow")

    def test_ops_handles_deep_and_large_inputs(self):
        value = "sudo"
        for _ in range(20):
            value = [value]
        payload = {
            "hookEventName": "preToolUse",
            "toolName": "bash",
            "toolArgs": {"command": "sudo true", "noise": [value] * 200},
        }
        self.assertEqual(self.emit(self.ops, payload)["permissionDecision"], "ask")


if __name__ == "__main__":
    unittest.main()

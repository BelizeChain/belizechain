"""Validate BelizeChain agent customizations without external dependencies."""

import ast
import json
from pathlib import Path
import re
import sys

WORKSPACE = Path(__file__).resolve().parents[3]
REPOSITORIES = (
    "belizechain",
    "ui",
    "infra",
    "kinich-quantum",
    "nawal-ai",
    "pakit-storage",
    "gem",
    "belizechain.org",
)


def fail(message):
    print(f"FAIL: {message}")
    return 1


def main():
    errors = 0
    agent_names = {}
    canonical_guard = WORKSPACE / "belizechain/.github/hooks/belizechain-ops-guard.py"
    canonical_bytes = canonical_guard.read_bytes()

    for repository in REPOSITORIES:
        root = WORKSPACE / repository
        guard = root / ".github/hooks/belizechain-ops-guard.py"
        if guard.read_bytes() != canonical_bytes:
            errors += fail(f"{repository}: ops guard differs from canonical")

        for path in (root / ".github/agents").glob("*.agent.md"):
            text = path.read_text()
            name_match = re.search(r'^name:\s*"([^"]+)"', text, re.MULTILINE)
            if not name_match:
                errors += fail(f"{path}: missing agent name")
                continue
            name = name_match.group(1)
            if name in agent_names:
                errors += fail(f"duplicate agent name {name}: {agent_names[name]} and {path}")
            agent_names[name] = path

            if path.name == "belizechain-review.agent.md":
                tools_match = re.search(r"^tools:\s*\[([^]]+)\]", text, re.MULTILINE)
                if not tools_match:
                    errors += fail(f"{path}: missing tools")
                else:
                    tools = {tool.strip() for tool in tools_match.group(1).split(",")}
                    if tools != {"read", "search", "web"}:
                        errors += fail(f"{path}: reviewer tools must be read/search/web")

    for path in (WORKSPACE / "belizechain/.github/hooks").iterdir():
        if path.suffix == ".json":
            json.loads(path.read_text())
        elif path.suffix == ".py":
            ast.parse(path.read_text())

    json.loads((WORKSPACE / "infra/.vscode/extensions.json").read_text())
    gem_settings = json.loads((WORKSPACE / "gem/.vscode/settings.json").read_text())
    for project in gem_settings["rust-analyzer.linkedProjects"]:
        if not (WORKSPACE / "gem" / project).is_file():
            errors += fail(f"missing Rust Analyzer project: {project}")

    if errors:
        return 1
    print(f"PASS: {len(REPOSITORIES)} repos; {len(agent_names)} unique agents; canonical hooks; JSON/Python syntax")
    return 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAX_ENTRY_LINES = 60
SKIPPED = ("web/src/content/", "CHANGELOG.md", ".agents/", ".claude/", "wasm/sqlite/", "src/gallery/")
LINK = re.compile(r"\[[^\]]*\]\(([^)\s]+)\)")
FENCE = re.compile(r"^```.*?^```", re.M | re.S)
CODE_PATH = re.compile(r"`((?:\.\./)?(?:src|scripts|docs|tests|crates|demo|tools|packaging|wasm|locales|themes|resources|\.github)/[\w./-]+)`")


def anchors(text):
    headings = re.findall(r"^#+ (.+)$", FENCE.sub("", text), re.M)
    return {re.sub(r"[^\w\- ]", "", h.lower()).strip().replace(" ", "-") for h in headings}


def check(name):
    path = ROOT / name
    text = path.read_text()
    prose = FENCE.sub("", text)
    for target in LINK.findall(prose):
        if re.match(r"[a-z]+:", target) or target.startswith("../../"):
            continue
        file, _, anchor = target.partition("#")
        linked = path.parent / file if file else path
        if not linked.exists():
            yield f"{name}: broken link {target}"
        elif anchor and linked.suffix == ".md" and anchor not in anchors(linked.read_text()):
            yield f"{name}: no heading for {target}"
    for target in CODE_PATH.findall(prose):
        if not (ROOT / target).exists() and not (path.parent / target).exists():
            yield f"{name}: missing path {target}"


def main():
    listed = subprocess.check_output(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "*.md"], cwd=ROOT, text=True
    )
    names = [n for n in listed.splitlines() if not n.startswith(SKIPPED) and (ROOT / n).exists()]
    problems = [problem for name in names for problem in check(name)]
    entry_lines = len((ROOT / "AGENTS.md").read_text().splitlines())
    if entry_lines > MAX_ENTRY_LINES:
        problems.append(f"AGENTS.md: {entry_lines} lines, over {MAX_ENTRY_LINES}; move content out and link to it")
    print("\n".join(problems) or f"{len(names)} documents checked, no broken links or paths")
    return bool(problems)


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""差分で足した crates/core の名前を挙げ、電脳麻将のソースに同じ語があるかを表にする。

語は、大文字小文字と `_` を除いて比べる（`NengRong` と `neng_rong` は同じ）。
同じ語がある、は、役割まで同じという意味ではない。役割は読んで確かめる。
"""

import argparse
import re
import subprocess
import sys
from pathlib import Path

CORE_TAG = "v1.4.1"
AI_COMMIT = "8c7b67d"
SRC = "crates/core/src"
SKIP = {"new", "from", "fmt", "default", "eq", "index", "index_mut", "into_iter"}

ITEM = re.compile(r"\b(struct|enum|trait|type|mod|fn|const|static)\s+([A-Za-z_]\w*)")
HEAD = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(struct|enum)\s+\w+[^;]*\{")
FIELD = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?([a-z_]\w*)\s*:")
VARIANT = re.compile(r"^\s*([A-Z]\w*)\s*(?:[,({=]|$)")
TOKEN = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")
STRING = re.compile(r'"(?:\\.|[^"\\])*"')


def run(*args, cwd=None):
    return subprocess.run(args, capture_output=True, text=True, check=True, cwd=cwd).stdout


def norm(name):
    return name.replace("_", "").lower()


def code(line):
    return STRING.sub('""', line).split("//")[0]


def declarations(text):
    found = []
    stack = []
    depth = 0
    lines = text.splitlines()
    for i, raw in enumerate(lines, 1):
        if raw.strip() == "#[cfg(test)]" and i < len(lines) and re.match(r"\s*mod\s", lines[i]):
            break
        line = code(raw)
        if stack and depth == stack[-1][1] + 1:
            kind = stack[-1][0]
            m = (FIELD if kind == "struct" else VARIANT).match(line)
            if m and not line.lstrip().startswith("#"):
                found.append((m.group(1), "field" if kind == "struct" else "variant", i))
        for m in ITEM.finditer(line):
            found.append((m.group(2), m.group(1), i))
        head = HEAD.match(line)
        if head:
            stack.append((head.group(1), depth))
        depth += line.count("{") - line.count("}")
        while stack and depth <= stack[-1][1]:
            stack.pop()
    return found


def added_lines(base):
    diff = run("git", "diff", "-U0", base, "--", SRC)
    added, path = {}, None
    for line in diff.splitlines():
        if line.startswith("+++ b/"):
            path = line[6:]
            added[path] = set()
        elif line.startswith("@@") and path:
            m = re.search(r"\+(\d+)(?:,(\d+))?", line)
            start, count = int(m.group(1)), int(m.group(2) or 1)
            added[path].update(range(start, start + count))
    return added


def base_names(base):
    names = set()
    for path in run("git", "ls-tree", "-r", "--name-only", base, SRC).split():
        if path.endswith(".rs"):
            text = run("git", "show", f"{base}:{path}")
            names.update((path, norm(n), k) for n, k, _ in declarations(text))
    return names


def clone(repo):
    paths = run("ghq", "list", "-p").split()
    hit = [p for p in paths if p.endswith(f"/kobalab/{repo}")]
    if not hit:
        sys.exit(f"{repo} の clone がない。`ghq get kobalab/{repo}` で取る。")
    return Path(hit[0])


def pinned(path, args, want):
    got = run("git", "-C", str(path), *args).strip()
    if got != want:
        sys.exit(f"{path} は {got}。{want} に合わせる（`git -C {path} checkout {want}`）。")


def majiang_tokens(core, ai):
    tokens = {}
    for root in [core / "lib", ai / "lib", ai / "legacy"]:
        for js in sorted(root.rglob("*.js")) if root.exists() else []:
            for i, raw in enumerate(js.read_text().splitlines(), 1):
                for t in TOKEN.findall(code(raw)):
                    tokens.setdefault(norm(t), f"{js.relative_to(root.parent.parent)}:{i}")
    return tokens


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--base", default="origin/main")
    args = ap.parse_args()

    core, ai = clone("majiang-core"), clone("majiang-ai")
    pinned(core, ["describe", "--tags"], CORE_TAG)
    pinned(ai, ["rev-parse", "--short", "HEAD"], AI_COMMIT)

    base = run("git", "merge-base", args.base, "HEAD").strip()
    existing = base_names(base)
    tokens = majiang_tokens(core, ai)

    rows, seen = [], set()
    for path, lines in sorted(added_lines(base).items()):
        if not path.endswith(".rs") or not Path(path).exists():
            continue
        for name, kind, line in declarations(Path(path).read_text()):
            key = (path, name, kind)
            if line in lines and (path, norm(name), kind) not in existing and name not in SKIP and key not in seen:
                seen.add(key)
                rows.append((name, kind, f"{path}:{line}", tokens.get(norm(name))))

    print("| Rust の名前 | 種類 | 場所 | 電脳麻将の同じ語（最初の出現） |")
    print("|---|---|---|---|")
    for name, kind, place, hit in rows:
        print(f"| `{name}` | {kind} | {place} | {f'`{hit}`' if hit else 'なし'} |")
    missing = sum(1 for r in rows if not r[3])
    print(f"\n{len(rows)} 件、同じ語がない: {missing} 件")


if __name__ == "__main__":
    main()

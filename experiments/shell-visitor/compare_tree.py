"""Compare Tree-sitter Bash command names and byte spans on the RFC corpus."""

import json
from pathlib import Path

import tree_sitter_bash
from tree_sitter import Language, Parser


def command_span(node):
    name = node.child_by_field_name("name")
    if name is None:
        raise ValueError("Missing command name")
    literal = [part.type for part in name.named_children] == ["word"]
    return (name.text.decode() if literal else "?", name.start_byte, name.end_byte)


def commands(node):
    if node.type == "command":
        yield command_span(node)
    for child in node.named_children:
        yield from commands(child)


def shell_spans(case):
    return [tuple(f[:3]) for f in case["facts"] if f[3] != "child"]


def compare(parser, case):
    root = parser.parse(case["input"].encode()).root_node
    expected = shell_spans(case)
    if not expected:
        return "invalid" if root.has_error else "mismatch"
    return compare_valid(root, expected)


def compare_valid(root, expected):
    if root.has_error:
        return "rejected"
    return "matched" if list(commands(root)) == expected else "mismatch"


def main():
    parser = Parser(Language(tree_sitter_bash.language()))
    corpus = Path(__file__).resolve().parents[2] / "docs/rfcs/0011-shell-cases.json"
    rows = json.loads(corpus.read_text(encoding="utf-8"))
    groups = {}
    for case in rows:
        result = compare(parser, case)
        groups.setdefault(result, []).append(case["id"])
    print(json.dumps(groups, sort_keys=True))
    verify(groups)


def verify(groups):
    matched = [i for i in range(1, 23) if i not in (4, 5, 15, 16)]
    if groups != {"matched": matched, "invalid": [15, 16], "rejected": [4, 5]}:
        raise SystemExit("Parser results changed. Review the comparison.")


if __name__ == "__main__":
    main()

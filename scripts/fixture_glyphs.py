"""電脳麻将のテストデータ（JSON）を、牌文字のコメント付きの YAML にして target/fixtures-glyphs/ に書く。

使い方: python3 scripts/fixture_glyphs.py
"""

import json
import re
from pathlib import Path

# 字牌 z1〜z7（東南西北白發中）の順に並べた牌文字の番号。数牌は萬子・索子・筒子の順で連番。
ROOT = Path(__file__).resolve().parent.parent
FIXTURES = ROOT / "crates/core/tests/fixtures"
OUT = ROOT / "target/fixtures-glyphs"

ZIHAI = [0x1F000, 0x1F001, 0x1F002, 0x1F003, 0x1F006, 0x1F005, 0x1F004]
CHUN = chr(ZIHAI[6])
SUIT_BASE = {"m": 0x1F007, "s": 0x1F010, "p": 0x1F019}
MARKS = "-+=*"
NOTATION = re.compile(r"[mpsz][0-9][0-9mpsz,+=*-]*")


def glyph(suit, digit):
    if suit == "z":
        if not "1" <= digit <= "7":
            raise ValueError(f"z{digit}")
        return chr(ZIHAI[int(digit) - 1])
    rank = 5 if digit == "0" else int(digit)
    return chr(SUIT_BASE[suit] + rank - 1) + ("0" if digit == "0" else "")


def glyphs(notation):
    out = []
    suit = None
    for c in notation:
        if c in "mpsz":
            suit = c
        elif c.isdigit():
            out.append(glyph(suit, c))
        elif c == ",":
            out.append(",")
        else:
            out[-1] += c
    return join(out)


def join(tokens):
    # 中だけ全角（2マス）なので、半角の牌と空白（合わせて2マス）に揃えて、空白を入れない
    s = ""
    for i, t in enumerate(tokens):
        s += t
        if i + 1 < len(tokens) and not (t == CHUN and tokens[i + 1] != ","):
            s += " "
    return s


def is_notation(v):
    return isinstance(v, str) and NOTATION.fullmatch(v) is not None


def emit(v, indent):
    """(行のリスト, 最後の行に付けるコメント) を返す。コメントは牌文字。"""
    pad = "  " * indent
    if is_notation(v):
        return [json.dumps(v)], glyphs(v)
    if isinstance(v, list) and v and all(is_notation(x) for x in v):
        return [json.dumps(v)], "  ".join(glyphs(x) for x in v)
    if isinstance(v, dict) and v:
        lines = ["{"]
        items = list(v.items())
        for i, (k, x) in enumerate(items):
            lines += entry(f'{pad}  {json.dumps(k, ensure_ascii=False)}: ', x, indent + 1, i < len(items) - 1)
        lines.append(pad + "}")
        return lines, None
    if isinstance(v, list) and any(isinstance(x, (dict, list)) for x in v):
        lines = ["["]
        for i, x in enumerate(v):
            lines += entry(f"{pad}  ", x, indent + 1, i < len(v) - 1)
        lines.append(pad + "]")
        return lines, None
    return [json.dumps(v, ensure_ascii=False)], None


def entry(prefix, v, indent, comma):
    lines, comment = emit(v, indent)
    lines[0] = prefix + lines[0]
    if comma:
        lines[-1] += ","
    if comment:
        lines[-1] += f"  # {comment}"
    return lines


def render(data):
    lines, _ = emit(data, 0)
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for src in sorted(FIXTURES.glob("*.json")):
        dst = OUT / f"{src.stem}.yaml"
        dst.write_text(render(json.loads(src.read_text(encoding="utf-8"))), encoding="utf-8")
        print(dst)

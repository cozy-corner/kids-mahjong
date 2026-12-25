import sys
from pathlib import Path

EXTENSIONS = {".png", ".jpg", ".jpeg", ".gif", ".svg", ".webp", ".avif", ".bmp", ".ico"}
SIGNATURES = (b"\x89PNG", b"\xff\xd8\xff", b"GIF8", b"BM6", b"\0\0\1\0")


def is_image(path):
    if path.suffix.lower() in EXTENSIONS:
        return True
    head = path.read_bytes()[:1024]
    if head.startswith(SIGNATURES):
        return True
    if head[:4] == b"RIFF" and head[8:12] == b"WEBP":
        return True
    if head[4:12] in (b"ftypavif", b"ftypavis"):
        return True
    text = head.removeprefix(b"\xef\xbb\xbf").lstrip()
    return text.startswith(b"<svg") or (text.startswith(b"<?xml") and b"<svg" in text)


def main(directory):
    root = Path(directory)
    files = [path for path in root.rglob("*") if path.is_file()]
    if not files:
        print(f"{directory}: 調べるファイルがない", file=sys.stderr)
        return 1
    found = [p for p in files if "tiles" in p.relative_to(root).parts[:-1] or is_image(p)]
    for path in found:
        print(f"{path}: 画像か tiles/ のファイルは、ビルドに入れない", file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("usage: check_dist.py <dir>")
    sys.exit(main(sys.argv[1]))

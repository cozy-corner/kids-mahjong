import tempfile
import unittest
from pathlib import Path

from check_dist import main

PNG = b"\x89PNG\r\n\x1a\n" + bytes(8)


def run(files):
    with tempfile.TemporaryDirectory() as directory:
        for name, data in files.items():
            path = Path(directory, name)
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        return main(directory)


class CheckDist(unittest.TestCase):
    def test_web_files_only(self):
        self.assertEqual(
            run(
                {
                    "index.html": b"<!doctype html><title></title>",
                    "assets/index.js": b"const a = '<svg>';",
                    "assets/index.css": b".pai {}",
                    "assets/core.wasm": b"\0asm\x01\0\0\0",
                }
            ),
            0,
        )

    def test_image_extension(self):
        for name in ["a.png", "a.PNG", "a.jpg", "a.jpeg", "a.gif", "a.svg", "a.webp", "a.avif"]:
            with self.subTest(name):
                self.assertEqual(run({f"assets/{name}": b""}), 1)

    def test_image_bytes_under_another_name(self):
        for data in [
            PNG,
            b"\xff\xd8\xff\xe0",
            b"GIF89a",
            b"RIFF\0\0\0\0WEBPVP8 ",
            b"\0\0\0\x1cftypavif",
            b'<?xml version="1.0"?>\n<svg xmlns="http://www.w3.org/2000/svg"/>',
            b"\xef\xbb\xbf\n<svg></svg>",
        ]:
            with self.subTest(data[:12]):
                self.assertEqual(run({"assets/a.js": data}), 1)

    def test_tiles_directory(self):
        self.assertEqual(run({"tiles/ext": b"png"}), 1)

    def test_missing_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            self.assertEqual(main(f"{directory}/dist"), 1)

    def test_empty_directory(self):
        self.assertEqual(run({}), 1)


if __name__ == "__main__":
    unittest.main()

import unittest

from fixture_glyphs import glyphs, render


class Glyphs(unittest.TestCase):
    def test_tiles(self):
        self.assertEqual(glyphs("m19p19s19"), "🀇 🀏 🀙 🀡 🀐 🀘")

    def test_honors(self):
        self.assertEqual(glyphs("z1234567"), "🀀 🀁 🀂 🀃 🀆 🀅 🀄")

    def test_no_space_after_chun(self):
        self.assertEqual(glyphs("z771m1"), "🀄🀄🀀 🀇")
        self.assertEqual(glyphs("m1z7,z777="), "🀇 🀄 , 🀄🀄🀄↑")

    def test_red_five(self):
        self.assertEqual(glyphs("m0p0s0"), "🀋0 🀝0 🀔0")

    def test_meld_keeps_mark_position(self):
        self.assertEqual(glyphs("m123,m34-0"), "🀇 🀈 🀉 , 🀉 🀊 ← 🀋0")
        self.assertEqual(glyphs("z111="), "🀀 🀀 🀀 ↑")
        self.assertEqual(glyphs("m111+1"), "🀇 🀇 🀇 → 🀇")

    def test_riichi_mark(self):
        self.assertEqual(glyphs("m1*"), "🀇 *")

    def test_invalid_honor(self):
        with self.assertRaises(ValueError):
            glyphs("z0")
        with self.assertRaises(ValueError):
            glyphs("z8")


class Render(unittest.TestCase):
    def test_comments_follow_notation(self):
        out = render([{"shoupai": "m1", "n": 1, "q": ["m1", "z7"], "name": "断幺九"}])
        self.assertIn('"shoupai": "m1",  # 🀇\n', out)
        self.assertIn('"q": ["m1", "z7"],  # 🀇  🀄\n', out)
        self.assertNotIn("断幺九\",  #", out)

    def test_empty_and_plain_values_have_no_comment(self):
        out = render({"baopai": [], "fu": 30, "damanguan": None})
        self.assertNotIn("#", out)


if __name__ == "__main__":
    unittest.main()

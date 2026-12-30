from unittest import TestCase
import correct
import report
import run


class Labels(TestCase):
    def test_distinct(self):
        keys = correct.names()
        self.assertEqual(len(keys), 19)
        for method in ("ridge", "cart", "makoto"):
            direct = "direct-" + method
            self.assertEqual(
                keys.index("upstream-" + direct), report.ORIG.index(direct)
            )
            self.assertEqual(
                keys.index(direct), len(report.ORIG) + run.ALL.index(direct)
            )
            self.assertNotEqual(keys.index("upstream-" + direct), keys.index(direct))

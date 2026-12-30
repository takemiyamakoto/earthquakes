"""Synthetic boundary and intervention checks."""

import csv
import io
from unittest import TestCase, main
from unittest.mock import Mock, patch

import deletion as d
import numpy as np
import padding


class Probe(TestCase):
    def test_midnight_cutoff_and_quotes(self):
        source = Mock()
        source.open.return_value = io.StringIO(
            "id,time,place\n"
            '1,2011-12-31T23:59:59Z,"one, two"\n'
            "2,2012-01-01T00:00:00Z,three\n"
            "3,2012-03-05T00:00:00Z,four\n"
        )
        catalog = d.Prefix(source)
        with catalog.open() as stream:
            visible = list(csv.DictReader(stream))
        self.assertEqual(len(visible), 1)
        self.assertEqual(visible[0]["place"], "one, two")
        self.assertEqual((catalog.kept, catalog.removed), (1, 2))

    def test_copy_preserves_inputs(self):
        z = np.array(
            [(d.T, 0.4, 2, 3, 6.0)],
            dtype=[("day", int), ("mu", float), ("y", int), ("n", int), ("x", float)],
        )
        z.flags.writeable = False
        alt = d.without_labels(z)
        self.assertEqual(alt.tolist(), [(d.T, 0.0, 0, 0, 6.0)])
        self.assertEqual(z.tolist(), [(d.T, 0.4, 2, 3, 6.0)])
        blank = padding.pad(alt, 2)
        self.assertEqual(blank[:1].tolist(), alt.tolist())
        self.assertEqual(blank[1:].tolist(), [(d.T + 1, 0.0, 0, 0, 0.0)] * 2)

    def test_label_path_trips(self):
        with patch.object(d.common, "old", lambda *args: d.check.source.actual(None)):
            with self.assertRaisesRegex(ValueError, "requested label"):
                d.masked(1, 0, None, None)


if __name__ == "__main__":
    main()

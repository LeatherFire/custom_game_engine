"""Run in Blender's bundled Python with NumPy and OpenImageIO."""
from pathlib import Path
import tempfile
import unittest
import numpy as np
from irradiance import encode, check, save


class Encoding(unittest.TestCase):
    def test_conventional_rgb_is_unchanged(self):
        # Every 8-bit value in the original sRGB palette round-trips.
        c = np.arange(256, dtype='f') / 255
        x = np.where(c <= .04045, c/12.92, ((c+.055)/1.055)**2.4) * 4
        rgb = np.tile(x.reshape(16,16,1), (1,1,3))
        data = encode(rgb, 4)
        self.assertEqual(data.shape, (16,16,3))
        np.testing.assert_array_equal(data[:,:,0].flatten(), np.arange(256))
        self.assertEqual(check(data, rgb, 4), (0, 0))

    def test_isolated_highlight_keeps_local_precision(self):
        rgb = np.zeros((10,10,3), dtype='f')
        rgb[:] = [.1,.054,.634]
        before = encode(rgb, 4)
        rgb[5,5] = [1.1,77.51,30.875]
        data = encode(rgb, 4)
        self.assertEqual(data.shape, (10,10,4))
        self.assertEqual(data[5,5,3], 13)
        self.assertEqual(data[5,4,3], 210)
        self.assertEqual(data[5,2,3], 255)
        np.testing.assert_array_equal(data[:3,:,:3], before[:3])
        self.assertEqual(check(data, rgb, 4)[0], 1)

    def test_png_roundtrip_and_full_range(self):
        rgb = np.geomspace(.0001,1020,3072,dtype='f').reshape(32,32,3)
        with tempfile.TemporaryDirectory() as tmp:
            for img in (np.minimum(rgb,4), rgb):
                save(Path(tmp)/'field.png', img, 4)

    def test_reject_invalid_inputs(self):
        for k in (np.nan, np.inf, 1021):
            with self.assertRaises(ValueError):
                encode(np.full((1,2,3), k), 4)
        for k in (0, np.inf, 512):
            with self.assertRaises(ValueError):
                encode(np.ones((2,2,3)), k)


if __name__ == '__main__':
    unittest.main()

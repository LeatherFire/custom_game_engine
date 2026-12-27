"""Linear diffuse light in RGB + an optional divisor.

The first three channels are sRGB. Alpha is a linear divisor, never coverage.
Avoid changing quantization over the normal range. Grow only the brightest
pixels' range into immediate neighbours to protect bilinear transitions.
"""
from pathlib import Path
import numpy as np
import OpenImageIO as oi


def encode(linear, span):
    if not (.125 <= span <= 256 and linear.ndim == 3 and linear.shape[2] == 3
            and min(linear.shape) > 0 and np.isfinite(linear).all()):
        raise ValueError("Invalid diffuse light or range")
    rgb = np.maximum(linear / span, 0)
    peak = np.max(rgb, axis=2)
    alpha = None
    if np.max(peak) > 1:
        if np.max(peak) > 255:
            raise ValueError("Insufficient lightmap range")
        radius = 2
        # Bound precision loss on dim neighbours of small hot objects.
        limit = np.maximum(peak, 1)
        lower = np.ceil(127.5 / limit)
        limit *= 1.21
        extended = np.pad(peak, radius, mode='edge')
        h, w = peak.shape
        for y in range(2 * radius + 1):
            for x in range(2 * radius + 1):
                np.maximum(peak, extended[y:y+h, x:x+w], out=peak)
        np.minimum(peak, limit, out=peak)
        # A small divisor (especially 1 or 2) has coarse steps. Keep the
        # scaled peak of every HDR sample in [.5, 1] even after rounding.
        # Half a code step in sRGB then gives <0.6% error relative to peak.
        alpha = np.maximum(lower, np.floor(255 / np.maximum(peak, 1))).astype('uint8')
        rgb *= (alpha.astype('f') / 255)[..., None]
    srgb = np.where(rgb < .0031308, 12.92 * rgb, 1.055 * np.power(rgb, 1/2.4) - .055)
    data = np.rint(np.clip(srgb, 0., 1.) * 255).astype('uint8')
    return data if alpha is None else np.dstack([data, alpha])


def check(data, rgb, span):
    normal = data[:, :, :3].astype('f') / 255
    linear = np.where(normal < .04045, normal / 12.92, ((normal + .055) / 1.055)**2.4)
    linear *= span
    if data.shape[2] == 4:
        assert data[:, :, 3].min() > 0
        linear *= 255 / data[:, :, 3:].astype('f')
    peak = np.max(rgb, axis=2)
    error = np.abs(linear - np.maximum(rgb, 0))
    high = peak > span
    relative = np.max(error[high] / peak[high, None]) if high.any() else 0
    assert relative < .006, relative
    return int(high.sum()), float(relative)


def save(path: Path, rgb, span):
    data = encode(rgb, span)
    height, width, channels = data.shape
    spec = oi.ImageSpec(width, height, channels, oi.UINT8)
    # OpenImageIO normally un-premultiplies colour before encoding PNG.
    spec.attribute("oiio:UnassociatedAlpha", 1)
    image = oi.ImageOutput.create(str(path))
    if not (image and image.open(str(path), spec)
            and image.write_image(np.ascontiguousarray(data)) and image.close()):
        raise RuntimeError(f"Cannot write {path}")
    source = oi.ImageInput.open(str(path), spec)
    if not source:
        raise RuntimeError(f"Cannot read back {path}")
    try:
        decoded = source.read_image(format=oi.UINT8)
    finally:
        source.close()
    if not np.array_equal(decoded, data):
        raise ValueError(f"PNG changed light data in {path}")
    del decoded
    high, error = check(data, rgb, span)
    print(path.name, channels, 'channels,', high, 'HDR texels, maximum high-range error',
          f'{100 * error:.3f}%', flush=True)

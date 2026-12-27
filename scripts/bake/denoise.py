"""Filter an HDR irradiance atlas before quantization. Offline only."""
import os
from pathlib import Path
import subprocess
import tempfile
import numpy as np


def lightmap(pixels):
    h, w, channels = pixels.shape
    assert channels == 3
    with tempfile.TemporaryDirectory(prefix='luma-incident-') as folder:
        src, dst = [Path(folder) / name for name in ('linear.pfm', 'filtered.pfm')]
        with src.open('wb') as file:
            file.write(f'PF\n{w} {h}\n-1.0\n'.encode())
            np.ascontiguousarray(pixels[::-1], dtype='<f4').tofile(file)
        subprocess.run([
            os.environ.get('OIDN_DENOISE', 'oidnDenoise'), '--device', 'cpu',
            '--threads', '4', '--filter', 'RTLightmap', '--hdr', src,
            '--quality', 'high', '--output', dst,
        ], check=True)
        with dst.open('rb') as file:
            assert file.readline().strip() == b'PF'
            assert list(map(int, file.readline().split())) == [w,h]
            assert float(file.readline()) == -1
            return np.fromfile(file, dtype='<f4').reshape(h,w,3)[::-1]

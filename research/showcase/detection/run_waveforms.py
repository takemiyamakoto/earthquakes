"""Waveform replay driver. Run archive.py before this script."""
from archive import CACHE, save
from waveforms import run

if __name__=='__main__':
    save(CACHE/'waveforms.json',run())

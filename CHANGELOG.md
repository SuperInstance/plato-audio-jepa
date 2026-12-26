# Changelog

## 0.2.0

- `compute_spectrum` only looked at the first 16 DFT bins (below 234 Hz for a
  1024-sample buffer at 16 kHz), so higher sounds were missed. Its 16 values now
  are bands covering 0 to half the sample rate. Long input is processed in frames.
- The deadband no longer compares only the common part of spectra of different
  lengths, and never skips NaN input.
- Tiles carry the time they were made instead of 0.
- The licence field now says MIT, as the LICENSE file does.
- Documentation says plainly that there is no learned model here.

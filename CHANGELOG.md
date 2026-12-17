# Changelog

## [2.0.0] - 2026-12-15
### Crate
- MSRV 1.91

### Changes
- Fixed many typos
- Changed division-by-zero to saturate instead of panic
- Improved `USE_LZ`
- Added new "single-shift" binary long division functions
- Simplified all macro signatures
- Signed division implementations are now made with the new `impl_signed` macro instead
- Changed the set of functions made by the "implement" flag

# Changelog

All notable changes to Termical are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Until 1.0.0, a minor version may contain breaking changes.

## [Unreleased]

### Added

- The Morrison Kühlsen logo now shows on Windows Terminal 1.22 or newer.

### Changed

- **Breaking:** MK Calc is now called Termical. The command is `termical` instead of `mkcalc`, and the
  language variable is `TERMICAL_LANG` instead of `MKCALC_LANG`. To upgrade, run
  `cargo uninstall mkcalc` and install again.
- Windows Terminal gets the 24-bit dark and light themes instead of the terminal's own colors.

### Fixed

- Unavailable keys no longer look darker than the available ones in the light theme, on terminals that
  darken dim text.

## [0.1.0] - 2026-12-22

First version, under the name MK Calc.

### Added

- Counting mode: factorials, arrangements, combinations with and without repetition, circular
  permutations, derangements, multinomials, Stirling and Catalan numbers.
- Expression mode: exact fractions for everything rational, and a running error bound for roots,
  logarithms, exponentials and Φ, so that only guaranteed digits are shown.
- Step-by-step explanation of every result, history, memory and `Ans`.
- Terminal app with keyboard and mouse, dark and light themes, and the logo on terminals with the kitty
  graphics protocol.
- Desktop window with the same modes.
- English and Brazilian Portuguese.

[Unreleased]: https://github.com/morrisonkuhlsen/mkcalc/compare/b23414d...HEAD
[0.1.0]: https://github.com/morrisonkuhlsen/mkcalc/tree/b23414d

# Changelog

All notable changes to Termical are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Until 1.0.0, a minor version may contain breaking changes.

## [Unreleased]

## [0.2.0] - 2026-12-22

### Added

- Prebuilt programs for Linux, Windows and macOS, with SHA-256 checksums ([#19]).
- Counting mode: factorial down to a number, as in `60·59·58·57·56·55`.
- One-shot mode: `termical 'C(52,5)'` prints the answer and exits. It also reads one expression per line
  from a pipe, and takes `--steps` and `--json` ([#21]).
- `F8` copies the result, and pressed again copies it with the expression, in the terminal and in the
  window ([#22]).
- Expressions accept `sqrt`, `phi`, `pi` and `P(n,k)` ([#23]).
- The terminal app starts with the light or dark theme that matches the terminal background ([#24]).
- The Morrison Kühlsen logo now shows on Windows Terminal 1.22 or newer.

### Changed

- **Breaking:** MK Calc is now called Termical. The command is `termical` instead of `mkcalc`, and the
  language variable is `TERMICAL_LANG` instead of `MKCALC_LANG`. To upgrade, run
  `cargo uninstall mkcalc` and install again.
- Windows Terminal gets the 24-bit dark and light themes instead of the terminal's own colors.

### Fixed

- The message for a name that does not exist shows the whole word.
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

[#19]: https://github.com/morrisonkuhlsen/termical/issues/19
[#21]: https://github.com/morrisonkuhlsen/termical/issues/21
[#22]: https://github.com/morrisonkuhlsen/termical/issues/22
[#23]: https://github.com/morrisonkuhlsen/termical/issues/23
[#24]: https://github.com/morrisonkuhlsen/termical/issues/24
[Unreleased]: https://github.com/morrisonkuhlsen/termical/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/morrisonkuhlsen/termical/compare/b23414d...v0.2.0
[0.1.0]: https://github.com/morrisonkuhlsen/termical/tree/b23414d

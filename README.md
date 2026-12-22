<h1 align="center">Termical</h1>

<p align="center">
  <b>The terminal calculator that would rather refuse than lie to you.</b>
</p>

<p align="center">
  A probability and statistics calculator that lives in your terminal. Exact fractions instead of
  floating-point dust, real tail probabilities instead of zeros, and every answer explained step by step.
  Pure Rust, one binary under 1 MB.
</p>

<p align="center">
  <a href="https://github.com/morrisonkuhlsen/termical/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/morrisonkuhlsen/termical/ci.yml?branch=main&style=flat-square&label=CI"></a>
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-b7410e?style=flat-square&logo=rust&logoColor=white">
  <img alt="Built with Ratatui" src="https://img.shields.io/badge/TUI-Ratatui-14161c?style=flat-square">
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-2540d8?style=flat-square"></a>
  <img alt="Status: early development, version 0.2.0" src="https://img.shields.io/badge/status-early%20%C2%B7%200.2.0-8a94a6?style=flat-square">
</p>

<p align="center">
  <img src="docs/images/demo.gif" width="900" alt="Termical in a terminal: choosing the combination key with the arrows, computing C(60, 6) = 50,063,860 with its steps, then 100!-100!+1 = 1, 0.1+0.2-0.3 = 0 and 1-Φ(8) = 6.22e-16, and switching to the light theme">
</p>

## Try this on your calculator

| Expression | Typical floating point¹ | Termical |
|---|---|---|
| `0.1 + 0.2 − 0.3` | `5.55e-17` | **`0`** |
| `10^20 + 1 − 10^20` | `0` | **`1`** |
| `√(2)^2 − 2` | `4.44e-16` | **`0`** |
| `1 − Φ(8)`, the chance of an 8-sigma event | `6.66e-16` (7% off) | **`6.220960574e-16`** |
| `1 − Φ(9)` | `0` | **`1.128588406e-19`** |
| `exp(40) + 2 − exp(40)` | `0` (the answer is 2) | **refuses, and tells you why** |

<sub>¹ Python 3 floats, with Φ written as `(1 + erf(x/√2)) / 2`.</sub>

The last row is the point of the project. Everything rational (decimals, `+ − × ÷`, integer powers,
factorials, combinations) is computed as an **exact fraction**. Roots, logarithms, exponentials and Φ carry
a **running error bound**, and the display only shows digits that bound guarantees. When no digit
survives, you get an explanation instead of a confident wrong number.

## Install

**Linux** (use `aarch64` instead of `x86_64` on ARM):

```sh
mkdir -p ~/.local/bin
curl -fsSL https://github.com/morrisonkuhlsen/termical/releases/latest/download/termical-x86_64-unknown-linux-musl.tar.gz | tar xz -C ~/.local/bin termical
```

**macOS** (use `x86_64` instead of `aarch64` on Intel):

```sh
mkdir -p ~/.local/bin
curl -fsSL https://github.com/morrisonkuhlsen/termical/releases/latest/download/termical-aarch64-apple-darwin.tar.gz | tar xz -C ~/.local/bin termical
```

If the command is not found, add `~/.local/bin` to your `PATH`.

**Windows**, in PowerShell; then open a new terminal:

```powershell
$dir = "$env:LOCALAPPDATA\Programs\termical"
Invoke-WebRequest https://github.com/morrisonkuhlsen/termical/releases/latest/download/termical-x86_64-pc-windows-msvc.zip -OutFile "$env:TEMP\termical.zip"
Expand-Archive "$env:TEMP\termical.zip" $dir -Force
[Environment]::SetEnvironmentVariable("Path", [Environment]::GetEnvironmentVariable("Path", "User") + ";$dir", "User")
```

The files and their `SHA256SUMS` are in the [releases](https://github.com/morrisonkuhlsen/termical/releases).

**With [Rust](https://rustup.rs)** 1.95 or newer, on any system:

```sh
cargo install --git https://github.com/morrisonkuhlsen/termical termical
termical
```

Or from a clone:

```sh
git clone https://github.com/morrisonkuhlsen/termical
cd termical
cargo run --release -p termical
```

It speaks **English and Brazilian Portuguese**, following your system language. To choose:

```sh
termical --lang en   # or: --lang pt, or set TERMICAL_LANG
```

Without opening the interface:

```sh
termical 'C(52,5)'            # 2598960
termical --steps 'C(60,6)'    # with the steps
echo '0.1+0.2-0.3' | termical # 0, one expression per line
termical --json '1-phi(8)'    # text, value and steps
```

Errors go to stderr, with exit code 1.

Your language is missing? [Help translate it](docs/TRANSLATING.md): no Rust needed.

## What it does

- **Shows its work.** Every result comes with the steps to redo it by hand.
- **Counts exactly.** Factorials, whole or down to a number (`60·59·…·55`), arrangements, combinations with and without repetition, circular
  permutations, derangements, multinomials, Stirling and Catalan numbers, with `n` up to 1000
  (200 for Stirling). 1000! does not overflow.
- **Evaluates expressions as you type**, with `Φ`, `ln`, `exp`, `√`, `C(n,k)`, `A(n,k)`, `CR(n,k)`, memory and `Ans`.
- **Takes plain typing.** `sqrt`, `phi`, `pi` and `P(n,k)` work too, and turn into the symbols.
- **Works in scripts.** `termical 'C(52,5)'` prints the answer and exits; `--steps` and `--json` say more.
- **Remembers.** The last results stay in the history; go back to any of them and keep editing.
- **Keyboard or mouse.** The whole keypad is clickable, and nothing requires the mouse.
- **Fits.** Wide terminals get a side panel, narrow ones stack it, tiny ones open it full screen.
- **Looks right.** Dark and light themes in 24-bit color, starting with the one your terminal uses, your own terminal colors when that is not
  available, and real images on Windows Terminal and on terminals with the kitty graphics protocol.

<table>
<tr>
<td width="50%"><img src="docs/images/steps-dark.png" alt="Dark theme: 1-Φ(8) = 6.220960574e-16, with the steps on the right"></td>
<td width="50%"><img src="docs/images/history-light.png" alt="Light theme, with the history of results on the right"></td>
</tr>
<tr>
<td><b>Step by step.</b> The right tail is computed directly, never as one minus something close to one.</td>
<td><b>History.</b> Pick any result to return to it.</td>
</tr>
</table>

## Keys

| Key | Action |
|---|---|
| digits, `+ - * / ^ ! ( ) ,` | type into the field |
| `Tab` | next field |
| `Enter` or `=` | save to the history |
| `↓`, arrows, `Enter` | pick a function |
| `F2` | switch mode |
| `F3` | light or dark |
| `F4` | steps or history |
| `F5` · `F6` · `F7` | ± · store in memory · recall memory |
| `F8` | copy the result; press again to copy it with the expression |
| `Delete` · `Backspace` | clear the field · delete |
| `Ctrl+Q` | quit |

In Portuguese the comma is the decimal mark, so function arguments are separated by `;`: `C(5;2)*1,5` there is `C(5,2)*1.5` in English.

## Why trust it

Wrong numbers are treated as the worst possible bug.

- **Reference values** generated separately, with 60 digits for the distributions, that the code must match.
- **Random expressions:** the test suite builds tens of thousands of expression trees and checks each one
  against an independent evaluator.
- **No panics on input:** the terminal app is tested with random keys and clicks across 150 random screen sizes.
- **A core with zero dependencies.** All the math, including the big integers, lives in [`nucleo/`](nucleo).

Found a wrong digit? Please [open an issue](https://github.com/morrisonkuhlsen/termical/issues) with the expression.

## Roadmap

- [x] Counting and expressions, in the terminal and in a window
- [ ] 15 probability distributions with quantiles and plots
- [ ] Events, Bayes and random variables
- [ ] Descriptive statistics and regression
- [ ] Confidence intervals and hypothesis tests
- [ ] Matrices, ANOVA, chi-squared and Markov chains
- [x] Prebuilt binaries

## Architecture

| Folder | What it holds |
|---|---|
| [`nucleo/`](nucleo) | the math: no dependencies, no interface, no I/O |
| [`comum/`](comum) | state and colors shared by both interfaces |
| [`tui/`](tui) | the terminal app, with [Ratatui](https://ratatui.rs) |
| [`app/`](app) | the same calculator in a desktop window, with [egui](https://github.com/emilk/egui): `cargo run --release -p app` |

A mode describes its keys and fields and computes a result; both interfaces draw any mode from that
description, so each new mode shows up in the terminal and in the window.

## Contributing

Issues and pull requests are welcome, in English or Portuguese. Code, comments and internal documents
are in Portuguese; the interface texts sit next to their translation. Before sending a change, run `./scripts/verificar.sh`: it must end with `tudo certo`
("all good").

A change that users will notice also gets a line under *Unreleased* in the [changelog](CHANGELOG.md).

Good places to start: a [translation](https://github.com/morrisonkuhlsen/termical/labels/translation), testing on terminals we have not tried, and expressions that
break it.

## License and credits

MIT, see [LICENSE](LICENSE). The desktop window embeds [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono)
under the [SIL Open Font License](app/fontes/LICENSE). The Morrison Kühlsen name and logo identify the
project and are not covered by the MIT license.

Built by [Morrison Kühlsen](https://github.com/morrisonkuhlsen), making statistics accessible, visual and
engaging. If Termical caught a digit your calculator missed, a ⭐ helps others find it.

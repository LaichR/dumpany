# Changelog

## [Unreleased]

## [0.5.0] - 2026-12-22

### Added

- Optional `continuation_margin` on `Context` to set an absolute continuation column without moving the first line.

## [0.4.0] - 2026-12-20

### Fixed

- Continue wrapping after oversized words, preserving separators between fragments that remain on the same line.
- Wrap text only at spaces and tabs, keeping punctuation attached to words to avoid punctuation-only lines.
- Keep word fragments together across consecutive text calls instead of treating call boundaries as wrap positions.

## [0.3.0] - 2026-12-19

### Fixed

- Wrap appended text before an unbreakable fragment when needed, and discard separator spaces and tabs after automatic line breaks while preserving indentation and context alignment.

## [0.2.0] - 2026-12-18

### Fixed

- Account for following delimiters when wrapping joins, and break before the first item when needed.

## [0.1.0] - 2026-11-14

### Added

- Initial feature set:
  - Text output to Python streams with configurable line width and line endings.
  - Indivisible text through `NoBreak` and `Dumper.no_break()`, with Unicode character-based wrapping and a 65,535-character limit per no-break value.
  - Recursive composition of iterables, Python objects, and dump operations.
  - Line breaks and explicit indentation changes.
  - Nested, aligned contexts with prefixes, prologues, and epilogues.
  - Optional inline context closing with `new_line=False`; indentation changes always end the line.
  - `NoBreakRegion` for composed output and iterators, continuing at the current position without automatic wrapping and preserving explicit line breaks.
  - Configurable initial wrapping through `Dumper(auto_wrap=...)` and nested `AutoWrapRegion` overrides that restore the enclosing mode on exit.
  - Joining content with delimiters.
  - Configurable joins with `BreakPolicy.Inherit`, `Always`, and `AsNeeded`, including explicit breaks inside no-break regions.
  - Explicit output finalization without closing the supplied stream.
  - Optional finalization without a trailing newline through `finish(new_line=False)`.
  - Python user documentation and type stubs.

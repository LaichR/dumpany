# Changelog

## [Unreleased]

## [0.5.0] - 2026-12-22

### Added

- Optional absolute continuation margins for contexts, preserving the first line's position and restoring enclosing alignment on close.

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
  - Text output with configurable line width, line endings, and indentation.
  - Indivisible text through `NoBreak` and `Dumper::no_break`, with Unicode character-based wrapping and a 65,535-character limit per no-break value.
  - Nested, aligned contexts with prefixes, prologues, and epilogues.
  - Optional inline context closing; indentation changes always end the line.
  - Nested no-break regions that continue at the current position, suppressing automatic wrapping while preserving explicit line breaks.
  - Configurable initial automatic wrapping and nested `AutoWrapRegion` overrides that restore the enclosing mode on exit.
  - Composition through iterators, joins, tuples, and the `Dump` trait.
  - Configurable joins with `Inherit`, `Always`, and `AsNeeded` break policies.
  - Explicit output finalization.
  - Optional finalization without a trailing newline for inline text fragments.

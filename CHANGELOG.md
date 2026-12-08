# Changelog

Every release of the `privateterms` crate, newest first. release-plz writes each entry
from the Conventional Commits a release carries.

## [Unreleased]

## [0.2.0](https://github.com/nickderobertis/privateterms/compare/v0.1.3...v0.2.0) - 2026-12-08

### Added

- *(spec)* [**breaking**] add blocking and public regular-expression patterns to private-terms declarations ([#39](https://github.com/nickderobertis/privateterms/pull/39))

## [0.1.3](https://github.com/nickderobertis/privateterms/compare/v0.1.2...v0.1.3) - 2026-11-17

### Performance

- *(matcher)* build a matcher without eagerly constructing the contributor prefilter ([#31](https://github.com/nickderobertis/privateterms/pull/31))

## [0.1.2](https://github.com/nickderobertis/privateterms/compare/v0.1.1...v0.1.2) - 2026-11-04

### Performance

- *(matcher)* clear clean non-ASCII text without normalizing it ([#10](https://github.com/nickderobertis/privateterms/pull/10))

## [0.1.1](https://github.com/nickderobertis/privateterms/compare/v0.1.0...v0.1.1) - 2026-11-03

### Performance

- *(matcher)* scan text with no private term at little more than the cost of reading it ([#7](https://github.com/nickderobertis/privateterms/pull/7))

## [0.1.0](https://github.com/nickderobertis/privateterms/releases/tag/v0.1.0) - 2026-11-03

### Added

- publish the private-terms specification, its Rust SDK and its conformance suite ([#2](https://github.com/nickderobertis/privateterms/pull/2))

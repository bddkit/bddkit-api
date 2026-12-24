# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0](https://github.com/bddkit/bddkit-api/compare/v0.2.1...v0.3.0) - 2026-12-24

### Fixed

- *(steps)* [**breaking**] send the request body without the line breaks of the """ lines

## [0.2.1](https://github.com/bddkit/bddkit-api/compare/v0.2.0...v0.2.1) - 2026-12-21

### Fixed

- *(srp)* pad M1 to the digest width in the rfc5054 M2
- *(steps)* stop marking the two null-value assertions as negative
- *(deps)* update crates with RustSec advisories or yanked versions

### Other

- *(examples)* show body, request-building and SRP steps against Smocker
- *(readme)* add config types and defaults, failure classes and the steps the README never named
- *(assert)* use bddkit-crate-json's ends_in_count instead of a local copy
- check dependencies with cargo deny

## [0.2.0](https://github.com/bddkit/bddkit-api/compare/v0.1.1...v0.2.0) - 2026-12-14

### Added

- *(json)* [**breaking**] filters, selections and count steps for JSON paths

### Other

- JSON paths section and a filter and count example

## [0.1.1](https://github.com/bddkit/bddkit-api/compare/v0.1.0...v0.1.1) - 2026-11-29

### Added

- extract a response header into a variable ([#16](https://github.com/bddkit/bddkit-api/pull/16))
- mark the negative assertion steps ([#33](https://github.com/bddkit/bddkit-api/pull/33))

### Other

- test against bddkit 0.6.0, config paths relative to the config folder
- add a docker-compose.yml for the Smocker the examples use ([#28](https://github.com/bddkit/bddkit-api/pull/28))
- describe the plugin as of bddkit 0.5.0
- test against bddkit 0.5.0 instead of the rc.3 candidate ([#24](https://github.com/bddkit/bddkit-api/pull/24))

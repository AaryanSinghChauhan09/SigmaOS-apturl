# Changelog

## Unreleased

### Added

- real apturl CLI — parse apt: URLs, resolve to apt-get argv (2026-12-04, `cb90456`)

### Fixed

- --help prints usage to stdout and exits 0 (2026-12-14, `44c733d`)

### Changed

- to_apt_command: upgrade uses install --only-upgrade (2026-12-09, `4d4f970`)
- remove 3 dead orphan modules (unreachable scaffold files) (2026-11-21, `a370ad6`)

# Changelog

## [1.10.0] - 2026-12-17

### Added
- correct merged commits with [[commit_overrides]] ([#72](https://github.com/iamgp/ReleaseX/issues/72))

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

---
Full Changelog: https://github.com/iamgp/ReleaseX/compare/v1.9.4...v1.10.0

## [1.9.4] - 2026-09-07

### Fixed
- inherit submodule authentication ([#70](https://github.com/iamgp/ReleaseX/issues/70))

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

---
Full Changelog: https://github.com/iamgp/ReleaseX/compare/v1.9.3...v1.9.4

## [1.9.3] - 2026-09-07

### Fixed
- authenticate credentialed clone origins ([#68](https://github.com/iamgp/ReleaseX/issues/68))

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

---
Full Changelog: https://github.com/iamgp/ReleaseX/compare/v1.9.2...v1.9.3

## [1.9.2] - 2026-09-07

### Fixed
- configure auth before cloning submodules ([#66](https://github.com/iamgp/ReleaseX/issues/66))

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

---
Full Changelog: https://github.com/iamgp/ReleaseX/compare/v1.9.1...v1.9.2

## [1.9.1] - 2026-09-07

### Fixed
- authenticate submodules in release clones ([#64](https://github.com/iamgp/ReleaseX/issues/64))

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

---
Full Changelog: https://github.com/iamgp/ReleaseX/compare/v1.9.0...v1.9.1

## [1.9.0] - 2026-09-07

### Added
- recurse submodules in release clones ([#62](https://github.com/iamgp/ReleaseX/issues/62))

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

---
Full Changelog: https://github.com/iamgp/ReleaseX/compare/v1.8.0...v1.9.0

## [1.8.0] - 2026-09-06

### Added
- per-package release baselines and persisted selective plans ([#60](https://github.com/iamgp/ReleaseX/issues/60))

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

---
Full Changelog: https://github.com/iamgp/ReleaseX/compare/v1.7.0...v1.8.0

## Unreleased

### Added
- independent per-package release baselines, `--package` selection, and a committed schema 2 release manifest ([#59](https://github.com/iamgp/ReleaseX/issues/59))

## [1.7.0] - 2026-09-03

### Added
- zero-major bumps, current-version, lint, changelog links ([#54](https://github.com/iamgp/ReleaseX/issues/54))
- typescript ecosystem support ([#56](https://github.com/iamgp/ReleaseX/issues/56))

### Fixed
- tag current version for first release without tags ([#57](https://github.com/iamgp/ReleaseX/issues/57))

### Contributors
Thanks to our contributors for this release:
- @iamgp (3 commits)

---
Full Changelog: https://github.com/iamgp/ReleaseX/compare/v1.6.0...v1.7.0

## [1.6.0] - 2026-09-03

### Added
- support develop-to-main promotion PR previews and tag-only releases (#52)

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

## [1.5.0] - 2026-08-21

### Added
- add explicit recovery release version override (#49)

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

## [1.4.0] - 2026-08-20

### Added
- transactional workspace release plans (#45)
- add checked declarative replacements (#48)

### Changed
- configure Amp orb lifecycle

### Fixed
- preserve Python manifest formatting (#47)

### Contributors
Thanks to our contributors for this release:
- @iamgp (4 commits)

## [1.3.1] - 2026-05-11

### Fixed
- no-op empty monorepo release prs (#42)

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

## [1.3.0] - 2026-05-03

### Added
- add python prerelease workspace workflow (#40)

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

## [1.2.0] - 2026-03-31

### Added
- add --skip-published flag for idempotent publishes

### Contributors
Thanks to our contributors for this release:
- @iamgp (2 commits)

## [1.1.4] - 2026-03-28

### Fixed
- publish only changed release_set packages

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

## [1.1.3] - 2026-03-28

### Fixed
- keep release_set PRs on one branch

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

## [1.1.2] - 2026-03-28

### Fixed
- keep release_set root releases on repo tags (#35)

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

## [1.1.1] - 2026-03-28

### Fixed
- preserve contributor identity across releases (#33)

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

## [1.1.0] - 2026-03-28

### Added
- add release_set monorepo mode (#31)

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

## [1.0.8] - 2026-03-27

### Fixed
- ignore nested workspace version files for root packages

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

## [1.0.7] - 2026-03-27

### Fixed
- honor unified monorepo release flow

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

## [1.0.6] - 2026-03-27

### Fixed
- publish release assets from autorelease

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

## [1.0.5] - 2026-03-26

### Changed
- v1.0.1 (#17)
- v1.0.2 (#22)
- v1.0.3 (#24)
- v1.0.4 (#26)

### Fixed
- sync lockfile after 1.0.0 release (#16)
- prevent release PR loop and regenerate lockfiles on release (#19)
- sync lockfile after version bump (#20)
- bound unified monorepo release refs (#21)
- clean up release automation (#23)
- streamline release follow-up automation (#25)
- run autorelease from current checkout
- sync Cargo.lock for v1.0.4

### Contributors
Thanks to our contributors for this release:
- @iamgp (8 commits)

## [1.0.4] - 2026-03-26

### Changed
- v1.0.1 (#17)
- v1.0.2 (#22)
- v1.0.3 (#24)

### Fixed
- sync lockfile after 1.0.0 release (#16)
- prevent release PR loop and regenerate lockfiles on release (#19)
- sync lockfile after version bump (#20)
- bound unified monorepo release refs (#21)
- clean up release automation (#23)
- streamline release follow-up automation (#25)

### Contributors
Thanks to our contributors for this release:
- @iamgp (6 commits)

## [1.0.3] - 2026-03-26

### Changed
- v1.0.1 (#17)
- v1.0.2 (#22)

### Fixed
- sync lockfile after 1.0.0 release (#16)
- prevent release PR loop and regenerate lockfiles on release (#19)
- sync lockfile after version bump (#20)
- bound unified monorepo release refs (#21)
- clean up release automation (#23)

### Contributors
Thanks to our contributors for this release:
- @iamgp (5 commits)

## [1.0.2] - 2026-03-26

### Changed
- v1.0.1 (#17)

### Fixed
- sync lockfile after 1.0.0 release (#16)
- prevent release PR loop and regenerate lockfiles on release (#19)
- sync lockfile after version bump (#20)
- bound unified monorepo release refs (#21)

### Contributors
Thanks to our contributors for this release:
- @iamgp (4 commits)

## [1.0.1] - 2026-03-18

### Fixed
- sync lockfile after 1.0.0 release (#16)

### Contributors
Thanks to our contributors for this release:
- @iamgp (1 commit)

## [1.0.0] - 2026-03-18

### Added
- add auto-tag workflow and expand test coverage (#9)
- stabilise for 1.0 release (#12)

### Breaking Changes
- stabilise for 1.0 release (#12)

### Changed
- re-trigger autorelease after v0.4.0 binaries published
- fix placeholder URLs, add badges, expand tests and docs for 1.0 readiness
- cargo fmt

### Fixed
- use correct action reference in generate-ci output (#11)

### Contributors
Thanks to our contributors for this release:
- @iamgp (6 commits)

## [0.4.0] - 2026-03-17

### Added
- add ecosystem-aware project detection
- add rust publish support
- improve ecosystem-specific release workflows
- add cargo workspace introspection
- add go workspace and publish planning
- add crates.io release checks
- support workspace release analysis for rust and go
- support cascade bumps in go workspaces

### Changed
- sync lockfile after 0.3.0 release
- rename pyrls to relx
- document ecosystem-aware relx setup
- cover go and rust workspace flows
- make registry checks ecosystem-aware
- align workspace and branch checks with channels
- update workspace and publish guidance

### Contributors
Thanks to our contributors for this release:
- @iamgp (15 commits)

## [0.3.0] - 2026-03-17

### Added
- polish branch-aware release channels

### Changed
- reconcile 0.2.0 release metadata

### Contributors
Thanks to our contributors for this release:
- @iamgp (2 commits)

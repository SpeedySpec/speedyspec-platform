# Changelog

## [0.7.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-posts-contracts-v0.6.0...speedyspec-wp-posts-contracts-v0.7.0) (2026-12-20)


### ⚠ BREAKING CHANGES

* **wp-posts-contracts:** Uploads, Taxonomy and Comments lose methods and gain others; Rewrite gains extra_permastruct(). Implementations must follow.

### Features

* **wp-posts-contracts:** ports below the attachment, term and comment functions (0.7.0) ([#104](https://github.com/SpeedySpec/speedyspec-platform/issues/104)) ([9c0899c](https://github.com/SpeedySpec/speedyspec-platform/commit/9c0899cb2316772e93303b83d55903a5b986e948))

## [0.6.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-posts-contracts-v0.5.0...speedyspec-wp-posts-contracts-v0.6.0) (2026-12-10)


### ⚠ BREAKING CHANGES

* **admin:** content contracts (posts, media, terms, comments, links, dashboard, list tables) ([#86](https://github.com/SpeedySpec/speedyspec-platform/issues/86))

### Features

* **admin:** content contracts (posts, media, terms, comments, links, dashboard, list tables) ([#86](https://github.com/SpeedySpec/speedyspec-platform/issues/86)) ([7004c6f](https://github.com/SpeedySpec/speedyspec-platform/commit/7004c6fb0e018f46805a36552b23f9d27a6ec95d))

## [0.5.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-posts-contracts-v0.4.2...speedyspec-wp-posts-contracts-v0.5.0) (2026-12-08)


### Features

* settings contracts (settings API ports, and the screens' needs from taxonomy, posts, media, users, i18n and sites) ([#79](https://github.com/SpeedySpec/speedyspec-platform/issues/79)) ([7763f27](https://github.com/SpeedySpec/speedyspec-platform/commit/7763f27f52d670c4cc34fc6f562a259ac87c5a24))

## [0.4.2](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-posts-contracts-v0.4.1...speedyspec-wp-posts-contracts-v0.4.2) (2026-12-03)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * speedyspec-wp-hooks-contracts bumped from 0.2.1 to 0.2.2
    * speedyspec-wp-object-cache-contracts bumped from 0.2.0 to 0.2.1
    * speedyspec-php-serialize bumped from 0.3.0 to 0.3.1
  * dev-dependencies
    * speedyspec-hooks bumped from 0.2.0 to 0.2.1

## [0.4.1](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-posts-contracts-v0.4.0...speedyspec-wp-posts-contracts-v0.4.1) (2026-11-29)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * speedyspec-wp-hooks-contracts bumped from 0.2.0 to 0.2.1

## [0.4.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-posts-contracts-v0.3.1...speedyspec-wp-posts-contracts-v0.4.0) (2026-11-28)


### ⚠ BREAKING CHANGES

* **posts-contracts:** the write surface (posts and meta, phase 5) ([#24](https://github.com/SpeedySpec/speedyspec-platform/issues/24))

### Features

* **posts-contracts:** the write surface (posts and meta, phase 5) ([#24](https://github.com/SpeedySpec/speedyspec-platform/issues/24)) ([ab5f218](https://github.com/SpeedySpec/speedyspec-platform/commit/ab5f218a0690103a8187e38b9113c564e78d3f3c))

## [0.3.1](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-posts-contracts-v0.3.0...speedyspec-wp-posts-contracts-v0.3.1) (2026-11-27)


### Bug Fixes

* **posts-contracts:** server time carries DATE_ADD's microseconds ([#18](https://github.com/SpeedySpec/speedyspec-platform/issues/18)) ([24a5895](https://github.com/SpeedySpec/speedyspec-platform/commit/24a589549111027f6a5d61347bf49d693e259989))

## [0.3.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-posts-contracts-v0.2.0...speedyspec-wp-posts-contracts-v0.3.0) (2026-11-27)


### Features

* **posts-contracts:** the read surface and its statements ([#16](https://github.com/SpeedySpec/speedyspec-platform/issues/16)) ([c2b1236](https://github.com/SpeedySpec/speedyspec-platform/commit/c2b1236edcd42db65c1d62ce746e49065edc914c))

## [0.2.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-posts-contracts-v0.1.0...speedyspec-wp-posts-contracts-v0.2.0) (2026-11-26)


### Miscellaneous Chores

* publish readiness for every crate ([#6](https://github.com/SpeedySpec/speedyspec-platform/issues/6)) ([b93a8a0](https://github.com/SpeedySpec/speedyspec-platform/commit/b93a8a0caac9eb0d534d1892cffed0d3d2321241))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * speedyspec-php-serialize bumped from 0.2.0 to 0.3.0

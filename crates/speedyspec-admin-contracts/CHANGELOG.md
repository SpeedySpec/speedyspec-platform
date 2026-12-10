# Changelog

## [0.4.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-admin-contracts-v0.3.0...speedyspec-admin-contracts-v0.4.0) (2026-12-10)


### ⚠ BREAKING CHANGES

* **admin:** content contracts (posts, media, terms, comments, links, dashboard, list tables) ([#86](https://github.com/SpeedySpec/speedyspec-platform/issues/86))

### Features

* **admin:** content contracts (posts, media, terms, comments, links, dashboard, list tables) ([#86](https://github.com/SpeedySpec/speedyspec-platform/issues/86)) ([7004c6f](https://github.com/SpeedySpec/speedyspec-platform/commit/7004c6fb0e018f46805a36552b23f9d27a6ec95d))

## [0.3.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-admin-contracts-v0.2.0...speedyspec-admin-contracts-v0.3.0) (2026-12-07)


### Features

* people contracts (admin write scopes, users people ports, sites membership, privacy) ([#75](https://github.com/SpeedySpec/speedyspec-platform/issues/75)) ([4dbabbb](https://github.com/SpeedySpec/speedyspec-platform/commit/4dbabbbb8acd5e4bdfc69b069710386d575479d1))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * speedyspec-rest-contracts bumped from 0.3.0 to 0.4.0

## [0.2.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-admin-contracts-v0.1.1...speedyspec-admin-contracts-v0.2.0) (2026-12-03)


### ⚠ BREAKING CHANGES

* blogs_of_user takes speedyspec_wp_users_contracts::UserId instead of u64. The crate is not published yet. Super-admin checks and the current blog come from the users contracts (Capabilities::is_super_admin, Sites::current_blog_id).

### Features

* admin API shell contracts (admin-contracts 0.2.0; screen, scripts, sites; users auth and nonces) ([#64](https://github.com/SpeedySpec/speedyspec-platform/issues/64)) ([84f6208](https://github.com/SpeedySpec/speedyspec-platform/commit/84f6208628957e58b9f6c0578b732a6eb0e5699d))

## [0.1.1](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-admin-contracts-v0.1.0...speedyspec-admin-contracts-v0.1.1) (2026-12-01)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * speedyspec-rest-contracts bumped from 0.2.0 to 0.3.0

## Changelog

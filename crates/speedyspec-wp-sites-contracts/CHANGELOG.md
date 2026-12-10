# Changelog

## [0.3.1](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-sites-contracts-v0.3.0...speedyspec-wp-sites-contracts-v0.3.1) (2026-12-10)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * speedyspec-wp-users-contracts bumped from 0.7.0 to 0.8.0

## [0.3.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-sites-contracts-v0.2.0...speedyspec-wp-sites-contracts-v0.3.0) (2026-12-08)


### Features

* settings contracts (settings API ports, and the screens' needs from taxonomy, posts, media, users, i18n and sites) ([#79](https://github.com/SpeedySpec/speedyspec-platform/issues/79)) ([7763f27](https://github.com/SpeedySpec/speedyspec-platform/commit/7763f27f52d670c4cc34fc6f562a259ac87c5a24))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * speedyspec-wp-users-contracts bumped from 0.6.0 to 0.7.0

## [0.2.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-sites-contracts-v0.1.0...speedyspec-wp-sites-contracts-v0.2.0) (2026-12-07)


### Features

* people contracts (admin write scopes, users people ports, sites membership, privacy) ([#75](https://github.com/SpeedySpec/speedyspec-platform/issues/75)) ([4dbabbb](https://github.com/SpeedySpec/speedyspec-platform/commit/4dbabbbb8acd5e4bdfc69b069710386d575479d1))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * speedyspec-wp-users-contracts bumped from 0.5.0 to 0.6.0

## 0.1.0 (2026-12-03)


### ⚠ BREAKING CHANGES

* blogs_of_user takes speedyspec_wp_users_contracts::UserId instead of u64. The crate is not published yet. Super-admin checks and the current blog come from the users contracts (Capabilities::is_super_admin, Sites::current_blog_id).

### Features

* admin API shell contracts (admin-contracts 0.2.0; screen, scripts, sites; users auth and nonces) ([#64](https://github.com/SpeedySpec/speedyspec-platform/issues/64)) ([84f6208](https://github.com/SpeedySpec/speedyspec-platform/commit/84f6208628957e58b9f6c0578b732a6eb0e5699d))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * speedyspec-wp-users-contracts bumped from 0.4.1 to 0.5.0

## Changelog

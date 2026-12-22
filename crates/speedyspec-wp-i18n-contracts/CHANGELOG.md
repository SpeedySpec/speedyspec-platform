# Changelog

## [0.6.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-i18n-contracts-v0.5.0...speedyspec-wp-i18n-contracts-v0.6.0) (2026-12-22)


### Features

* **i18n-contracts:** RegistryArrays, the text domain registry's arrays as a port ([#108](https://github.com/SpeedySpec/speedyspec-platform/issues/108)) ([dfc2e2c](https://github.com/SpeedySpec/speedyspec-platform/commit/dfc2e2c81e4c633766b4f04d499bb4a955bbeb0b))

## [0.5.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-i18n-contracts-v0.4.0...speedyspec-wp-i18n-contracts-v0.5.0) (2026-12-13)


### Features

* **i18n-contracts:** the text domain loading ports ([#97](https://github.com/SpeedySpec/speedyspec-platform/issues/97)) ([85e2735](https://github.com/SpeedySpec/speedyspec-platform/commit/85e273559d673a4acbce11963e9f3477618c4515))

## [0.4.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-i18n-contracts-v0.3.0...speedyspec-wp-i18n-contracts-v0.4.0) (2026-12-08)


### Features

* settings contracts (settings API ports, and the screens' needs from taxonomy, posts, media, users, i18n and sites) ([#79](https://github.com/SpeedySpec/speedyspec-platform/issues/79)) ([7763f27](https://github.com/SpeedySpec/speedyspec-platform/commit/7763f27f52d670c4cc34fc6f562a259ac87c5a24))

## [0.3.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-i18n-contracts-v0.2.1...speedyspec-wp-i18n-contracts-v0.3.0) (2026-12-03)


### ⚠ BREAKING CHANGES

* blogs_of_user takes speedyspec_wp_users_contracts::UserId instead of u64. The crate is not published yet. Super-admin checks and the current blog come from the users contracts (Capabilities::is_super_admin, Sites::current_blog_id).

### Features

* admin API shell contracts (admin-contracts 0.2.0; screen, scripts, sites; users auth and nonces) ([#64](https://github.com/SpeedySpec/speedyspec-platform/issues/64)) ([84f6208](https://github.com/SpeedySpec/speedyspec-platform/commit/84f6208628957e58b9f6c0578b732a6eb0e5699d))

## [0.2.1](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-i18n-contracts-v0.2.0...speedyspec-wp-i18n-contracts-v0.2.1) (2026-12-03)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * speedyspec-hooks bumped from 0.2.0 to 0.2.1

## [0.2.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-i18n-contracts-v0.1.4...speedyspec-wp-i18n-contracts-v0.2.0) (2026-11-26)


### Features

* the seam platform: Container epoch, port proxies, #[port] and php_twin! (platform half) ([#5](https://github.com/SpeedySpec/speedyspec-platform/issues/5)) ([c32394e](https://github.com/SpeedySpec/speedyspec-platform/commit/c32394e5ecfa001fcd54b0831965e171a4d3eca1))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * speedyspec-hooks bumped from 0.1.4 to 0.2.0

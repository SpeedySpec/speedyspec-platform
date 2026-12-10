# Changelog

## [0.8.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-users-contracts-v0.7.0...speedyspec-wp-users-contracts-v0.8.0) (2026-12-10)


### Features

* **users-contracts:** sessions, auth cookies and sign-in ports (users port, phase 7) ([#85](https://github.com/SpeedySpec/speedyspec-platform/issues/85)) ([79c78c0](https://github.com/SpeedySpec/speedyspec-platform/commit/79c78c0eca155fe1c79529ada6a3ed87004154fd))

## [0.7.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-users-contracts-v0.6.0...speedyspec-wp-users-contracts-v0.7.0) (2026-12-08)


### Features

* settings contracts (settings API ports, and the screens' needs from taxonomy, posts, media, users, i18n and sites) ([#79](https://github.com/SpeedySpec/speedyspec-platform/issues/79)) ([7763f27](https://github.com/SpeedySpec/speedyspec-platform/commit/7763f27f52d670c4cc34fc6f562a259ac87c5a24))

## [0.6.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-users-contracts-v0.5.0...speedyspec-wp-users-contracts-v0.6.0) (2026-12-07)


### Features

* people contracts (admin write scopes, users people ports, sites membership, privacy) ([#75](https://github.com/SpeedySpec/speedyspec-platform/issues/75)) ([4dbabbb](https://github.com/SpeedySpec/speedyspec-platform/commit/4dbabbbb8acd5e4bdfc69b069710386d575479d1))
* **secrets-contracts:** the SecretsStore surface, get and get_or_create ([0f9dfea](https://github.com/SpeedySpec/speedyspec-platform/commit/0f9dfea0d405b55431ccbddf04f023aaa01a0ee6))
* **users-contracts:** keys, nonces and referer checks, as pluggable ports ([0f9dfea](https://github.com/SpeedySpec/speedyspec-platform/commit/0f9dfea0d405b55431ccbddf04f023aaa01a0ee6))

## [0.5.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-users-contracts-v0.4.1...speedyspec-wp-users-contracts-v0.5.0) (2026-12-03)


### ⚠ BREAKING CHANGES

* blogs_of_user takes speedyspec_wp_users_contracts::UserId instead of u64. The crate is not published yet. Super-admin checks and the current blog come from the users contracts (Capabilities::is_super_admin, Sites::current_blog_id).

### Features

* admin API shell contracts (admin-contracts 0.2.0; screen, scripts, sites; users auth and nonces) ([#64](https://github.com/SpeedySpec/speedyspec-platform/issues/64)) ([84f6208](https://github.com/SpeedySpec/speedyspec-platform/commit/84f6208628957e58b9f6c0578b732a6eb0e5699d))

## [0.4.1](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-users-contracts-v0.4.0...speedyspec-wp-users-contracts-v0.4.1) (2026-12-03)


### Documentation

* **users-contracts:** UserQueryClauses fails as WordPress does when a class is undeclared ([#63](https://github.com/SpeedySpec/speedyspec-platform/issues/63)) ([5af471f](https://github.com/SpeedySpec/speedyspec-platform/commit/5af471f6d10e792c818fd586f5f0b51430f280dd))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * speedyspec-wp-hooks-contracts bumped from 0.2.1 to 0.2.2
    * speedyspec-php-serialize bumped from 0.3.0 to 0.3.1

## [0.4.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-users-contracts-v0.3.0...speedyspec-wp-users-contracts-v0.4.0) (2026-12-03)


### Features

* **users-contracts:** the user query and count contracts ([#60](https://github.com/SpeedySpec/speedyspec-platform/issues/60)) ([4471950](https://github.com/SpeedySpec/speedyspec-platform/commit/4471950908ad8b2d02654e7b902f9cde3ef19b84))

## [0.3.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-users-contracts-v0.2.0...speedyspec-wp-users-contracts-v0.3.0) (2026-12-03)


### ⚠ BREAKING CHANGES

* **users-contracts:** Sites::switch_to_blog takes `site: &PhpValue` instead of `site: i64`.

### Features

* **users-contracts:** the current user contracts (users port, phase 3) ([#56](https://github.com/SpeedySpec/speedyspec-platform/issues/56)) ([de73751](https://github.com/SpeedySpec/speedyspec-platform/commit/de737515fc071d2887028ad5c08da28f9b74b762))

## [0.2.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-users-contracts-v0.1.0...speedyspec-wp-users-contracts-v0.2.0) (2026-12-02)


### Features

* **users-contracts:** the users read contracts (users port, phase 2) ([#54](https://github.com/SpeedySpec/speedyspec-platform/issues/54)) ([889de3b](https://github.com/SpeedySpec/speedyspec-platform/commit/889de3b11bac4144dc698a8f56378c044f448872))

## 0.1.0 (2026-12-02)


### Features

* **users-contracts:** the roles and capabilities contracts (users port, phase 1) ([#51](https://github.com/SpeedySpec/speedyspec-platform/issues/51)) ([d82ab2c](https://github.com/SpeedySpec/speedyspec-platform/commit/d82ab2cbcdc38c59481d11668a6327784c1006a7))

## Changelog

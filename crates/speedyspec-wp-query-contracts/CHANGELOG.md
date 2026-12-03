# Changelog

## [0.2.3](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-query-contracts-v0.2.2...speedyspec-wp-query-contracts-v0.2.3) (2026-12-03)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * speedyspec-wp-hooks-contracts bumped from 0.2.1 to 0.2.2
    * speedyspec-php-serialize bumped from 0.3.0 to 0.3.1

## [0.2.2](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-query-contracts-v0.2.1...speedyspec-wp-query-contracts-v0.2.2) (2026-12-01)


### Features

* **query-contracts:** the loop, the conditionals, and the ports they read (WP_Query phase 4) ([#49](https://github.com/SpeedySpec/speedyspec-platform/issues/49)) ([6ac0782](https://github.com/SpeedySpec/speedyspec-platform/commit/6ac0782f7f16e1b14bdcc64870f80f098db93c75))

## [0.2.1](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-query-contracts-v0.2.0...speedyspec-wp-query-contracts-v0.2.1) (2026-11-30)


### Features

* **query-contracts:** WP_Query's run side, the Comments port and the get_posts ports ([fb9beed](https://github.com/SpeedySpec/speedyspec-platform/commit/fb9beed1666fc9f38ba4adac6c66d1b3d98c83fa))


### Bug Fixes

* **query-contracts:** ObjectValues counts a live Countable, as get_posts() does ([fb9beed](https://github.com/SpeedySpec/speedyspec-platform/commit/fb9beed1666fc9f38ba4adac6c66d1b3d98c83fa))
* **query-contracts:** sanitize_title_for_query's neutral answer fails closed: a title passes only as a fixed point of the query-context sanitizer of at most 200 bytes, anything else is '' ([fb9beed](https://github.com/SpeedySpec/speedyspec-platform/commit/fb9beed1666fc9f38ba4adac6c66d1b3d98c83fa))

## [0.2.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-query-contracts-v0.1.1...speedyspec-wp-query-contracts-v0.2.0) (2026-11-29)


### ⚠ BREAKING CHANGES

* **query-contracts:** Terms::get_term_by takes field: &PhpValue instead of &[u8].

### Features

* **query-contracts:** query parser conformance, live-object walks and get_term_by's field (0.2.0) ([#37](https://github.com/SpeedySpec/speedyspec-platform/issues/37)) ([0749aa3](https://github.com/SpeedySpec/speedyspec-platform/commit/0749aa352dfd9d47b2300ced93f052706b2293d6))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * speedyspec-wp-hooks-contracts bumped from 0.2.0 to 0.2.1

## [0.1.1](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-wp-query-contracts-v0.1.0...speedyspec-wp-query-contracts-v0.1.1) (2026-11-29)


### Features

* **query-contracts:** WP_Query's parse state, QueryParser, and the TaxQuery, Terms and Users ports ([#32](https://github.com/SpeedySpec/speedyspec-platform/issues/32)) ([1628da1](https://github.com/SpeedySpec/speedyspec-platform/commit/1628da1ff8768e7c16425ceed4b7aa5e94fea67e))

## 0.1.0 (2026-11-29)


### Features

* **query-contracts:** the meta and date query contracts ([#28](https://github.com/SpeedySpec/speedyspec-platform/issues/28)) ([f41e67f](https://github.com/SpeedySpec/speedyspec-platform/commit/f41e67f7220bd7349c202a4762da9f9859f340f8))

## Changelog

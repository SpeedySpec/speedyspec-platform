# Changelog

## [0.12.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-php-v0.11.0...speedyspec-php-v0.12.0) (2026-12-22)


### Features

* **php:** native functions can take parameters by reference ([#106](https://github.com/SpeedySpec/speedyspec-platform/issues/106)) ([53fe0f5](https://github.com/SpeedySpec/speedyspec-platform/commit/53fe0f5bc743ecd717556d63e1066f95b5bd5a71))

## [0.11.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-php-v0.10.1...speedyspec-php-v0.11.0) (2026-12-13)


### Features

* **php:** native functions declare their parameters, so PHP named arguments work ([#100](https://github.com/SpeedySpec/speedyspec-platform/issues/100)) ([d499bc7](https://github.com/SpeedySpec/speedyspec-platform/commit/d499bc7239d01dcdec637692486608731f38680d))

## [0.10.1](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-php-v0.10.0...speedyspec-php-v0.10.1) (2026-12-13)


### Bug Fixes

* **php:** a failed module startup fails the boot ([#93](https://github.com/SpeedySpec/speedyspec-platform/issues/93)) ([561428e](https://github.com/SpeedySpec/speedyspec-platform/commit/561428e428d687cb7b3617a98800c8fb076ce31b))

## [0.10.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-php-v0.9.1...speedyspec-php-v0.10.0) (2026-12-12)


### ⚠ BREAKING CHANGES

* **php:** drop runtime-owned declarations from WordPress files as they compile ([#91](https://github.com/SpeedySpec/speedyspec-platform/issues/91))

### Features

* **php:** drop runtime-owned declarations from WordPress files as they compile ([#91](https://github.com/SpeedySpec/speedyspec-platform/issues/91)) ([47ed9fa](https://github.com/SpeedySpec/speedyspec-platform/commit/47ed9fa27b915c16bf862856d0912b2f86ad30ff))

## [0.9.1](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-php-v0.9.0...speedyspec-php-v0.9.1) (2026-12-10)


### Bug Fixes

* **php:** build the docs against ext-php-rs 0.17's docs.rs bindings ([#83](https://github.com/SpeedySpec/speedyspec-platform/issues/83)) ([f6eaf33](https://github.com/SpeedySpec/speedyspec-platform/commit/f6eaf3320d0304e82cf385eb489640ab90a4bdc8))

## [0.9.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-php-v0.8.4...speedyspec-php-v0.9.0) (2026-12-09)


### ⚠ BREAKING CHANGES

* **php:** speedyspec-php links ext-php-rs 0.17.0. Crates that pin ext-php-rs alongside it move to =0.17.0 and follow its migration guide (guide/src/migration-guides/v0.17.md).

### Features

* **php:** build on ext-php-rs 0.17.0 ([#81](https://github.com/SpeedySpec/speedyspec-platform/issues/81)) ([bbcf6c0](https://github.com/SpeedySpec/speedyspec-platform/commit/bbcf6c037a7e457a64ac747b6b6d8ebdde0df5dd))

## [0.8.4](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-php-v0.8.3...speedyspec-php-v0.8.4) (2026-12-03)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * speedyspec-hooks bumped from 0.2.0 to 0.2.1

## [0.8.3](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-php-v0.8.2...speedyspec-php-v0.8.3) (2026-12-03)


### Bug Fixes

* **php:** keep PHP references in hook argument arrays ([#58](https://github.com/SpeedySpec/speedyspec-platform/issues/58)) ([7b0e997](https://github.com/SpeedySpec/speedyspec-platform/commit/7b0e9973ed4b60be9545c818eb687fd494db6ebb))

## [0.8.2](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-php-v0.8.1...speedyspec-php-v0.8.2) (2026-11-30)


### Bug Fixes

* **build:** pin static-php-cli to its 2.8.5 release tarballs ([#38](https://github.com/SpeedySpec/speedyspec-platform/issues/38)) ([90820d4](https://github.com/SpeedySpec/speedyspec-platform/commit/90820d4633774d5da4626a18f788fbad353d7910))

## [0.8.1](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-php-v0.8.0...speedyspec-php-v0.8.1) (2026-11-27)


### Bug Fixes

* **php:** copy a zval's value and type, never its hash-chain word ([#19](https://github.com/SpeedySpec/speedyspec-platform/issues/19)) ([e5e94a0](https://github.com/SpeedySpec/speedyspec-platform/commit/e5e94a05092492a5f649ff6cc6c4d870f7fff5bf))

## [0.8.0](https://github.com/SpeedySpec/speedyspec-platform/compare/speedyspec-php-v0.7.0...speedyspec-php-v0.8.0) (2026-11-26)


### Features

* the seam platform: Container epoch, port proxies, #[port] and php_twin! (platform half) ([#5](https://github.com/SpeedySpec/speedyspec-platform/issues/5)) ([c32394e](https://github.com/SpeedySpec/speedyspec-platform/commit/c32394e5ecfa001fcd54b0831965e171a4d3eca1))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * speedyspec-hooks bumped from 0.1.4 to 0.2.0

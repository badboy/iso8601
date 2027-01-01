# Changelog

<!-- next-header -->

## [Unreleased](https://github.com/badboy/iso8601/compare/v0.6.13...main) - ReleaseDate
* accept zero months and days in durations in the alternative format, like `P0000-00-01T00:00:00`

## [0.6.13](https://github.com/badboy/iso8601/compare/v0.6.12...v0.6.13) - 2026-12-29

## [0.6.12](https://github.com/badboy/iso8601/compare/v0.6.11...v0.6.12) - 2026-12-29
* convert end-of-day times (`24:00:00`) to midnight of the next day instead of failing

## [0.6.11](https://github.com/badboy/iso8601/compare/v0.6.10...v0.6.11) - 2026-12-27
* accept U+2212 MINUS SIGN in negative time zone offsets

## [0.6.10](https://github.com/badboy/iso8601/compare/v0.6.9...v0.6.10) - 2026-12-26
* fix overflow panic converting a `Duration` with a large `millisecond` value into `core::time::Duration`

## [0.6.9](https://github.com/badboy/iso8601/compare/v0.6.8...v0.6.9) - 2026-12-25
* reject durations with an empty time designator, times past `24:00:00`, and time zone offsets of `+/-24:00`

## [0.6.8](https://github.com/badboy/iso8601/compare/v0.6.7...v0.6.8) - 2026-12-25
* convert leap-second times to chrono instead of failing

## [0.6.7](https://github.com/badboy/iso8601/compare/v0.6.6...v0.6.7) - 2026-12-25
* correctly convert ISO week dates to chrono

## [0.6.6](https://github.com/badboy/iso8601/compare/v0.6.5...v0.6.6) - 2026-09-10
* return a parser error instead of panicking on out-of-range duration values


## [0.6.5](https://github.com/badboy/iso8601/compare/v0.6.4...v0.6.5) - 2026-07-25
### Fixes

* correctly display negative offsets ([7af8cec](https://github.com/hoodie/iso8601/commit/7af8cec21c8caca82d5232ab5ba0d5833d7e198b))
* correctly display negative years ([b3ba5ad](https://github.com/hoodie/iso8601/commit/b3ba5ad21cf92a27ecb3517166d6230570d5d75e))
* correctly calculate tz offsets in seconds ([ea1b3a1](https://github.com/hoodie/iso8601/commit/ea1b3a1a45bcf6fb25a12dcd3fec4e02ca1889a6))
* allow for 53 week years ([a0e5295](https://github.com/hoodie/iso8601/commit/a0e5295fa1b0ee693b52bcac25c7f035e00fac5a))


## [0.6.4](https://github.com/badboy/iso8601/compare/v0.6.3...v0.6.4) - 2026-07-24

### Fixes

* correct week-day serialization
* zero-pad milliseconds in Time and Duration display

## [0.6.3](https://github.com/badboy/iso8601/compare/v0.6.2...v0.6.3) - 2025-05-15
* use millisecond when converting to chrono

## [0.6.2](https://github.com/badboy/iso8601/compare/v0.6.1...v0.6.2) - 2025-02-02

* update to nom 8
* refactor: move types into separate modules
* add a few more examples in lib

## [0.6.1](https://github.com/badboy/iso8601/compare/v0.6.0...v0.6.1) - 2023-02-12

* fix build status badge in README

## [0.6.0](https://github.com/badboy/iso8601/compare/v0.5.1...v0.6.0) - 2023-02-12

* add serde (de)serializer implementations
* add conversion to chrono as a feature
* make parser error messages more explicit

## [0.5.1](https://github.com/badboy/iso8601/compare/v0.5.0...v0.5.1) - 2022-11-09

* Fix accepted duration representations

## [0.5.0](https://github.com/badboy/iso8601/compare/v0.4.2...v0.5.0) - 2022-07-29

* Replace rounding-error prone floating point code with robust integer code ([#36](https://github.com/badboy/iso8601/pull/36) by @plugwash)
* Make low-level parsers public ([c80b169](https://github.com/badboy/iso8601/commit/c80b169c53716d63e4d56a9c10775a931d6ce0be))

## [0.4.2](https://github.com/badboy/iso8601/compare/v0.4.1...v0.4.2) - 2022-06-01
* Fix TZ offset minutes being replaced by hours

## [0.4.1](https://github.com/badboy/iso8601/compare/v0.4.0...v0.4.1) - 2021-11-21
* Add `Display` implementations for more exported structures (Duration)

## [0.4.0](https://github.com/badboy/iso8601/compare/v0.3.0...v0.4.0) - 2020-02-27

* Upgrade to [nom 5](http://unhandledexpression.com/general/2019/06/17/nom-5-is-here.html), getting rid of all parser macros ([#22](https://github.com/badboy/iso8601/pull/22)).
* Added support for ISO 8601 Durations ([#24](https://github.com/badboy/iso8601/pull/24), thanks to @zoewithabang).

## [0.3.0](https://github.com/badboy/iso8601/compare/v0.2.0...v0.3.0) - 2019-01-31

* Add `Display` implementations for exported structures
* Implemented `FromStr` for `Date`, `Time` and `DateTime`
* Upgraded to nom 4
* Formatted everything with `rustfmt`

## [0.2.0](https://github.com/badboy/iso8601/compare/v0.1.0...v0.2.0) - 2017-11-06

* Upgraded nom
* Added fuzzing targets
* Correctly overwrite hours and minutes in `Time#set_tz`
* Correct small error in README example

## 0.1.0 - 2017-11-06

Initial release

# Changelog

### [v0.6.13](https://github.com/badboy/iso8601/compare/v0.6.12...v0.6.13) (2026-12-29)

### [v0.6.12](https://github.com/badboy/iso8601/compare/v0.6.11...v0.6.12) (2026-12-29)

#### Fixes

* convert end-of-day 24:00 datetimes to chrono
([c139bf3](https://github.com/badboy/iso8601/commit/c139bf38bcd04cdee3912514d9d09e0e5623060a))

### [v0.6.11](https://github.com/badboy/iso8601/compare/v0.6.10...v0.6.11) (2026-12-27)

#### Fixes

* Accept U+2212 in time zone offsets
([850087a](https://github.com/badboy/iso8601/commit/850087a2ee20d644590ed923baa15a43ec057354)),
closes [#38](https://github.com/badboy/iso8601/issues/38)

### [v0.6.10](https://github.com/badboy/iso8601/compare/v0.6.9...v0.6.10) (2026-12-26)

#### Fixes

* avoid overflow when converting Duration with large milliseconds to core
Duration
([c6de80e](https://github.com/badboy/iso8601/commit/c6de80ef05e453babf87544e22db04f4b8ff303f))

### [v0.6.9](https://github.com/badboy/iso8601/compare/v0.6.8...v0.6.9) (2026-12-25)

### [v0.6.8](https://github.com/badboy/iso8601/compare/v0.6.7...v0.6.8) (2026-12-25)

### [v0.6.7](https://github.com/badboy/iso8601/compare/v0.6.6...v0.6.7) (2026-12-25)

#### Fixes

* map ISO week days to the right chrono weekday
([5623b8a](https://github.com/badboy/iso8601/commit/5623b8ac7da5a2c56e071d4e12540cd17561889a))

### [v0.6.6](https://github.com/badboy/iso8601/compare/v0.6.5...v0.6.6) (2026-09-10)

#### Fixes

* return a parser error instead of panicking on out-of-range duration values
([ec40db1](https://github.com/badboy/iso8601/commit/ec40db129453db9d0c76231aa6a663af06a29643))

### [v0.6.5](https://github.com/badboy/iso8601/compare/v0.6.4...v0.6.5) (2026-07-25)

#### Fixes

* correctly display negative offsets
([7af8cec](https://github.com/badboy/iso8601/commit/7af8cec21c8caca82d5232ab5ba0d5833d7e198b))
* correctly display negative years
([b3ba5ad](https://github.com/badboy/iso8601/commit/b3ba5ad21cf92a27ecb3517166d6230570d5d75e))
* correctly calculate tz offsets in seconds
([ea1b3a1](https://github.com/badboy/iso8601/commit/ea1b3a1a45bcf6fb25a12dcd3fec4e02ca1889a6))
* allow for 53 week years
([a0e5295](https://github.com/badboy/iso8601/commit/a0e5295fa1b0ee693b52bcac25c7f035e00fac5a))

### [v0.6.4](https://github.com/badboy/iso8601/compare/v0.6.3...v0.6.4) (2026-07-25)

#### Fixes

* correct week-day serialization
([f589080](https://github.com/badboy/iso8601/commit/f589080c4ad9b584d3d52de7ba4d5c74dbc6a2f1))
* zero-pad milliseconds in Time and Duration display
([ad8b854](https://github.com/badboy/iso8601/commit/ad8b854031e8a0b16abb3d5eada8cebfc3001c44))

### [v0.6.3](https://github.com/badboy/iso8601/compare/v0.6.2...v0.6.3) (2025-05-15)

#### Fixes

* use millisecond when converting to chrono
([dedefe6](https://github.com/badboy/iso8601/commit/dedefe68c42b0c0c5d120bceda55a096687610ec))

### [v0.6.2](https://github.com/badboy/iso8601/compare/v0.6.1...v0.6.2) (2025-02-02)

#### Fixes

* **dep:** update to nom 8
([1728cb0](https://github.com/badboy/iso8601/commit/1728cb097b5c81b0dc839bbbf90b2707d0da04a3))
* address lib.rs suggestions
([c0ffee5](https://github.com/badboy/iso8601/commit/c0ffee5c234d840850a9ca550d34b25197a75aa6))

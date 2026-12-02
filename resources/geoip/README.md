# GeoIP test database

`GeoIP2-City-Test.mmdb` is a tiny fixture database from the MaxMind-DB project
(<https://github.com/maxmind/MaxMind-DB>, `test-data/GeoIP2-City-Test.mmdb`), copied from the
`tests/data` directory of laravel-geoip. It holds fake records for a few documentation networks,
such as `81.2.69.142` (London, England), `2.125.160.216` (Boxford, England) and `89.160.20.112`
(Linköping, Sweden). It is not a real geolocation database.

MaxMind-DB is Copyright (c) 2013 - 2026 MaxMind, Inc. and is licensed under the Apache License 2.0
or the MIT License, at your option.

The demo uses this file when `GEOIP_DATABASE_PATH` does not point at an existing database. For real
lookups, download GeoLite2-City with `cargo run -- geoip:update` (needs a free MaxMind account) and
set `GEOIP_DATABASE_PATH`.

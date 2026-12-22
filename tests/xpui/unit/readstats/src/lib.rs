//! readstats' code that draws nothing, laid out as in the app: the support
//! helpers, the data (the log tally and the clock) and the model its cards
//! show. The app's `data` and `support` folders hold files that need the
//! reader too, so only the plain ones are taken, each by its path.
// The app's views use what these files make public, and only the tests use
// it here.
#![allow(dead_code, unused_imports)]

extern crate alloc;

#[path = "../../../../../apps/xpui/readstats/src/support/bytes.rs"]
mod bytes;
#[path = "../../../../../apps/xpui/readstats/src/data/clock.rs"]
mod clock;
#[path = "../../../../../apps/xpui/readstats/src/support/format.rs"]
mod format;
#[path = "../../../../../apps/xpui/readstats/src/support/json.rs"]
mod json;
#[path = "../../../../../apps/xpui/readstats/src/data/log.rs"]
mod log;
#[path = "../../../../../apps/xpui/readstats/src/model/mod.rs"]
mod model;

/// The app's `data` and `support` paths, as the files name them.
mod data {
    pub(crate) use super::{clock, log};
}
mod support {
    pub(crate) use super::{bytes, format, json};
}

#[cfg(test)]
mod tests;

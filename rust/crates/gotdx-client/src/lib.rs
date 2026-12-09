//! Async TDX quote client with a dynamic connection pool and main-market APIs.
//!
//! The wire codecs live in `gotdx-proto`; this crate adds options, TCP pool,
//! circuit breaking, empty-reply node switching and the high-level `Stock*`
//! convenience methods.

#![deny(unsafe_code)]

pub mod block;
#[cfg(feature = "blocking")]
pub mod blocking;
pub mod client;
mod conn;
pub mod error;
pub mod ex_client;
mod generated;
mod guard;
pub mod high;
pub mod hosts;
#[cfg(feature = "icfqs")]
pub mod icfqs;
mod low;
pub mod mac_client;
pub mod options;
pub mod subscribe;
pub mod table;

pub use block::{parse_block_flat, parse_block_groups, BlockFlatItem, BlockGroup};
pub use client::Client;
pub use error::{Error, Result};
pub use hosts::{
    broker_host_addresses, broker_hosts, ex_host_addresses, ex_hosts, fastest_address,
    fastest_host, icfqs_host_addresses, icfqs_hosts, mac_ex_host_addresses, mac_ex_hosts,
    mac_host_addresses, mac_hosts, main_host_addresses, main_hosts, probe_addresses, probe_hosts,
    HostInfo, HostProbeResult,
};
#[cfg(feature = "icfqs")]
pub use icfqs::{IcfqsClient, IcfqsCode, IcfqsTable};
pub use options::{ClientBuilder, ClientOptions, Mode};
pub use subscribe::{Subscriber, Subscription};

pub use gotdx_proto as proto;
pub use gotdx_types as types;

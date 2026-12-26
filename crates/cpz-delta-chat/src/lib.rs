// Release builds abort on a panic.
#![cfg_attr(not(test), deny(clippy::unwrap_used))]

pub mod app;
mod emojis;
pub mod rpc;

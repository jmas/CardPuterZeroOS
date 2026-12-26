//! Vibra: patterns and intensity on the Grove port. One screen, no
//! accounts, no network. The Grove UART TX pin drives a transistor key as
//! PWM, and the chosen pattern shapes its duty cycle.

pub mod app;
pub mod grove;
pub mod pattern;

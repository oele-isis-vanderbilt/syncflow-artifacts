//! Server pings that keep quiet WebSocket connections open through proxies.
//!
//! Browsers never send pings, so a socket with no traffic is dropped by any proxy with
//! an idle timeout. The client answers each ping with a pong, which counts as traffic.

use std::time::Duration;

use axum::{body::Bytes, extract::ws::Message};
use tokio::time::{Instant, Interval, MissedTickBehavior, interval_at};

/// Fires every `ping_interval_seconds`, or never when that is 0.
pub struct PingTimer(Option<Interval>);

impl PingTimer {
    /// A timer whose first tick is one full interval from now.
    pub fn new(interval_seconds: u64) -> Self {
        let interval = (interval_seconds > 0).then(|| {
            let period = Duration::from_secs(interval_seconds);
            let mut interval = interval_at(Instant::now() + period, period);
            // After a stall, ping once rather than in a burst.
            interval.set_missed_tick_behavior(MissedTickBehavior::Delay);
            interval
        });
        Self(interval)
    }

    /// Waits for the next tick; pends forever when pings are disabled.
    pub async fn tick(&mut self) {
        match &mut self.0 {
            Some(interval) => {
                interval.tick().await;
            }
            None => std::future::pending().await,
        }
    }
}

/// The ping frame sent on each tick.
pub fn ping() -> Message {
    Message::Ping(Bytes::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn disabled_timer_never_fires() {
        let mut timer = PingTimer::new(0);
        let fired = tokio::time::timeout(Duration::from_millis(50), timer.tick()).await;
        assert!(fired.is_err());
    }

    #[tokio::test]
    async fn first_tick_waits_a_full_interval() {
        let mut timer = PingTimer::new(1);
        let early = tokio::time::timeout(Duration::from_millis(500), timer.tick()).await;
        assert!(early.is_err());
    }
}

//! In-memory token-bucket rate limiting per client (requirement R6.4).
//! State is never persisted. IPv6 clients are grouped by /64 so that rotating addresses
//! inside one allocation does not bypass the limit.

use std::{
    collections::HashMap,
    net::IpAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Create,
    Modify,
    Flag,
    Challenge,
    Admin,
    Search,
    Report,
    Export,
}

#[derive(Debug, Clone, Copy)]
pub struct Rule {
    /// Maximum tokens (burst size).
    pub capacity: f64,
    /// Tokens added per second.
    pub refill_per_sec: f64,
}

impl Rule {
    /// `count` requests per `window` on average, allowing bursts of `burst`.
    pub fn per_window(count: u32, burst: u32, window: Duration) -> Self {
        Rule { capacity: f64::from(burst.max(1)), refill_per_sec: f64::from(count) / window.as_secs_f64() }
    }

    /// Multiply capacity and refill rate (tests only, `BAHNSTORY_RATE_LIMIT_SCALE`).
    pub fn scaled(self, factor: f64) -> Self {
        Rule { capacity: self.capacity * factor, refill_per_sec: self.refill_per_sec * factor }
    }

    pub fn unlimited() -> Self {
        Rule { capacity: 1e9, refill_per_sec: 1e9 }
    }
}

#[derive(Debug)]
struct Bucket {
    tokens: f64,
    updated: Instant,
}

/// Upper bound for tracked clients; beyond that, full buckets are pruned first.
const MAX_ENTRIES: usize = 200_000;

pub struct RateLimiter {
    rules: HashMap<Action, Rule>,
    inner: Mutex<Inner>,
}

struct Inner {
    buckets: HashMap<(Action, IpKey), Bucket>,
    last_prune: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IpKey(u128);

impl From<IpAddr> for IpKey {
    fn from(ip: IpAddr) -> Self {
        match ip {
            IpAddr::V4(v4) => IpKey(u128::from(u32::from(v4))),
            IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
                Some(v4) => IpKey(u128::from(u32::from(v4))),
                None => IpKey(u128::from(v6) & !((1u128 << 64) - 1) | (1u128 << 127)),
            },
        }
    }
}

impl IpKey {
    /// Coarser grouping for flag deduplication: IPv6 by /48 (a typical end-user allocation),
    /// so one customer cannot act as thousands of distinct reporters.
    pub fn flag_group(ip: IpAddr) -> Self {
        match IpKey::from(ip) {
            IpKey(v) if v >> 127 == 1 => IpKey(v & !((1u128 << 80) - 1)),
            other => other,
        }
    }

    /// Stable string form of the key (used for pseudonymised flag reporters).
    pub fn as_string(&self) -> String {
        format!("{:032x}", self.0)
    }
}

impl RateLimiter {
    pub fn new(rules: impl IntoIterator<Item = (Action, Rule)>) -> Self {
        RateLimiter {
            rules: rules.into_iter().collect(),
            inner: Mutex::new(Inner { buckets: HashMap::new(), last_prune: Instant::now() }),
        }
    }

    /// Take one token. `Err(seconds)` tells the caller how long to wait.
    pub fn check(&self, action: Action, ip: IpAddr) -> Result<(), u64> {
        self.check_at(action, ip, Instant::now())
    }

    fn check_at(&self, action: Action, ip: IpAddr, now: Instant) -> Result<(), u64> {
        let Some(rule) = self.rules.get(&action).copied() else { return Ok(()) };
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        // At capacity, prune at most once per second so a flood of new clients cannot make
        // every request pay for a full scan.
        if inner.buckets.len() >= MAX_ENTRIES && now.saturating_duration_since(inner.last_prune) >= Duration::from_secs(1) {
            inner.last_prune = now;
            Self::prune_locked(&mut inner.buckets, &self.rules, now);
        }
        let key = (action, IpKey::from(ip));
        if inner.buckets.len() >= MAX_ENTRIES && !inner.buckets.contains_key(&key) {
            // Still full: refuse unknown clients briefly instead of growing without bound.
            return Err(1);
        }
        let bucket = inner.buckets.entry(key).or_insert(Bucket { tokens: rule.capacity, updated: now });
        let elapsed = now.saturating_duration_since(bucket.updated).as_secs_f64();
        bucket.tokens = (bucket.tokens + elapsed * rule.refill_per_sec).min(rule.capacity);
        bucket.updated = now;
        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            Ok(())
        } else {
            let wait = (1.0 - bucket.tokens) / rule.refill_per_sec;
            Err(wait.ceil().max(1.0) as u64)
        }
    }

    /// Remove buckets that are full again (no information worth keeping).
    pub fn prune(&self) {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        inner.last_prune = now;
        Self::prune_locked(&mut inner.buckets, &self.rules, now);
    }

    fn prune_locked(buckets: &mut HashMap<(Action, IpKey), Bucket>, rules: &HashMap<Action, Rule>, now: Instant) {
        buckets.retain(|(action, _), bucket| {
            let Some(rule) = rules.get(action) else { return false };
            let elapsed = now.saturating_duration_since(bucket.updated).as_secs_f64();
            bucket.tokens + elapsed * rule.refill_per_sec < rule.capacity
        });
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.inner.lock().unwrap().buckets.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_and_refills() {
        let limiter = RateLimiter::new([(Action::Create, Rule::per_window(6, 3, Duration::from_secs(600)))]);
        let ip: IpAddr = "203.0.113.7".parse().unwrap();
        let start = Instant::now();
        for _ in 0..3 {
            assert!(limiter.check_at(Action::Create, ip, start).is_ok());
        }
        let wait = limiter.check_at(Action::Create, ip, start).unwrap_err();
        assert_eq!(wait, 100); // one token per 100 s
        assert!(limiter.check_at(Action::Create, ip, start + Duration::from_secs(100)).is_ok());
        // other clients and other actions are independent
        assert!(limiter.check_at(Action::Create, "203.0.113.8".parse().unwrap(), start).is_ok());
        assert!(limiter.check_at(Action::Flag, ip, start).is_ok());
    }

    #[test]
    fn groups_ipv6_by_64() {
        let a: IpAddr = "2001:db8:1:2:aaaa::1".parse().unwrap();
        let b: IpAddr = "2001:db8:1:2:bbbb::2".parse().unwrap();
        let c: IpAddr = "2001:db8:1:3::1".parse().unwrap();
        assert_eq!(IpKey::from(a), IpKey::from(b));
        assert_ne!(IpKey::from(a), IpKey::from(c));
        let d: IpAddr = "2001:db8:1:ffff::9".parse().unwrap();
        assert_eq!(IpKey::flag_group(a), IpKey::flag_group(d));
        assert_ne!(IpKey::flag_group(a), IpKey::flag_group("2001:db8:2::1".parse().unwrap()));
        assert_ne!(IpKey::flag_group("192.0.2.1".parse().unwrap()), IpKey::flag_group("192.0.2.2".parse().unwrap()));
        let mapped: IpAddr = "::ffff:192.0.2.1".parse().unwrap();
        assert_eq!(IpKey::from(mapped), IpKey::from("192.0.2.1".parse::<IpAddr>().unwrap()));
    }

    #[test]
    fn prunes_full_buckets() {
        let limiter = RateLimiter::new([(Action::Flag, Rule::per_window(600, 1, Duration::from_secs(600)))]);
        limiter.check(Action::Flag, "192.0.2.1".parse().unwrap()).unwrap();
        assert_eq!(limiter.len(), 1);
        std::thread::sleep(Duration::from_millis(1100));
        limiter.prune();
        assert_eq!(limiter.len(), 0);
    }
}

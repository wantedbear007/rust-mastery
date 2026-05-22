use chrono::Utc;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct TokenBucket {
    tokens: f64,
    max_tokens: f64,
    refill_rate: f64,
    last_refill: i64,
}

impl TokenBucket {
    pub fn new(max_tokens: f64, refill_rate: f64) -> Self {
        TokenBucket {
            tokens: max_tokens,
            max_tokens,
            refill_rate,
            last_refill: Utc::now().timestamp(),
        }
    }

    pub fn allow(&mut self) -> bool {
        self.refill();
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }

    pub fn remaining(&self) -> f64 {
        self.tokens
    }

    fn refill(&mut self) {
        let now = Utc::now().timestamp();
        let elapsed = now - self.last_refill;
        if elapsed > 0 {
            self.tokens =
                (self.tokens + elapsed as f64 * self.refill_rate).min(self.max_tokens);
            self.last_refill = now;
        }
    }
}

pub type BucketStore = Arc<Mutex<HashMap<String, TokenBucket>>>;

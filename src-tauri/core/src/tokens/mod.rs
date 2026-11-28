//! Token use of the Achaja session, background jobs and project agents: counted per voice
//! command (from the session's transcript) and per job / agent run (from `claude -p`'s result),
//! kept in state\tokens.jsonl, priced at API rates (an estimate: Achaja runs on a subscription),
//! summed into statistics, and used by the limits (a spoken warning near the plan's limit,
//! recurring jobs paused).

pub mod guard;
pub mod ledger;
pub mod price;
pub mod spoken;
pub mod stats;
pub mod transcript;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Token counts of one or more model calls. Cache writes are split by lifetime because the
/// one-hour cache costs more to write than the five-minute one.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Tokens {
    #[serde(default)]
    pub input: u64,
    #[serde(default)]
    pub output: u64,
    #[serde(default)]
    pub cache_read: u64,
    #[serde(default)]
    pub cache_5m: u64,
    #[serde(default)]
    pub cache_1h: u64,
}

fn count(usage: &Value, key: &str) -> u64 {
    usage.get(key).and_then(Value::as_u64).unwrap_or(0)
}

impl Tokens {
    pub fn add(&mut self, other: &Tokens) {
        self.input += other.input;
        self.output += other.output;
        self.cache_read += other.cache_read;
        self.cache_5m += other.cache_5m;
        self.cache_1h += other.cache_1h;
    }

    pub fn total(&self) -> u64 {
        self.input + self.output + self.cache_read + self.cache_5m + self.cache_1h
    }

    /// The API's `usage` object (transcript lines, the `usage` of a `claude -p` result).
    pub fn from_usage(usage: &Value) -> Tokens {
        let split = &usage["cache_creation"];
        let (five_minutes, one_hour) = (
            count(split, "ephemeral_5m_input_tokens"),
            count(split, "ephemeral_1h_input_tokens"),
        );
        // without the split every cache write counts as the cheaper five-minute one
        let rest = count(usage, "cache_creation_input_tokens").saturating_sub(five_minutes + one_hour);
        Tokens {
            input: count(usage, "input_tokens"),
            output: count(usage, "output_tokens"),
            cache_read: count(usage, "cache_read_input_tokens"),
            cache_5m: five_minutes + rest,
            cache_1h: one_hour,
        }
    }

    /// One model's entry of `modelUsage` in a `claude -p` result (camelCase).
    pub fn from_model_usage(usage: &Value) -> Tokens {
        let (five_minutes, one_hour) = (
            count(usage, "cacheCreationEphemeral5mInputTokens"),
            count(usage, "cacheCreationEphemeral1hInputTokens"),
        );
        let rest = count(usage, "cacheCreationInputTokens").saturating_sub(five_minutes + one_hour);
        Tokens {
            input: count(usage, "inputTokens"),
            output: count(usage, "outputTokens"),
            cache_read: count(usage, "cacheReadInputTokens"),
            cache_5m: five_minutes + rest,
            cache_1h: one_hour,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_both_usage_shapes() {
        let api = json!({"input_tokens": 2, "output_tokens": 200, "cache_read_input_tokens": 30, "cache_creation_input_tokens": 50,
            "cache_creation": {"ephemeral_1h_input_tokens": 40, "ephemeral_5m_input_tokens": 0}});
        assert_eq!(
            Tokens::from_usage(&api),
            Tokens {
                input: 2,
                output: 200,
                cache_read: 30,
                cache_5m: 10,
                cache_1h: 40
            }
        );
        let model = json!({"inputTokens": 1, "outputTokens": 4, "cacheReadInputTokens": 5, "cacheCreationInputTokens": 7, "cacheCreationEphemeral1hInputTokens": 7});
        let mut tokens = Tokens::from_model_usage(&model);
        assert_eq!(
            tokens,
            Tokens {
                input: 1,
                output: 4,
                cache_read: 5,
                cache_5m: 0,
                cache_1h: 7
            }
        );
        tokens.add(&Tokens {
            input: 1,
            ..Default::default()
        });
        assert_eq!(tokens.total(), 18);
    }
}

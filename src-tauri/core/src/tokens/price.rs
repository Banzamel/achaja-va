//! API prices per million tokens, used to estimate what the work would cost on the API. Built-in
//! defaults (the price list of November 2026) can be overridden or extended in config.json:
//! "pricing": {"claude-opus-5-5": {"input": 4, "output": 20, "cache_read": 0.2}}. A model is
//! matched by the longest key its id contains, so "opus" also covers future Opus versions.

use serde_json::Value;

use super::Tokens;
use crate::config::Config;

#[derive(Debug, Clone, PartialEq)]
pub struct Price {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_5m: f64,
    pub cache_1h: f64,
}

impl Price {
    /// Cache writes cost 1.25x (five minutes) and 2x (one hour) the input price.
    fn new(input: f64, output: f64, cache_read: f64) -> Price {
        Price {
            input,
            output,
            cache_read,
            cache_5m: input * 1.25,
            cache_1h: input * 2.0,
        }
    }
}

const DEFAULTS: &[(&str, f64, f64, f64)] = &[
    ("claude-fable-5-2", 8.0, 40.0, 0.2),
    ("claude-opus-5-5", 4.0, 20.0, 0.2),
    ("claude-sonnet-5-5", 2.0, 10.0, 0.1),
    ("claude-haiku-5-5", 0.1, 0.5, 0.01),
    ("fable", 10.0, 50.0, 1.0),
    ("mythos", 10.0, 50.0, 1.0),
    ("opus", 5.0, 25.0, 0.5),
    ("sonnet", 2.0, 10.0, 0.2),
    ("haiku", 1.0, 5.0, 0.1),
];

/// Cache reads cost a tenth of the input price when the config does not say.
const CACHE_READ_SHARE: f64 = 0.1;
const PER_MILLION: f64 = 1_000_000.0;

pub struct Prices(Vec<(String, Price)>);

impl Prices {
    pub fn defaults() -> Prices {
        Prices(
            DEFAULTS
                .iter()
                .map(|(key, input, output, cache_read)| (key.to_string(), Price::new(*input, *output, *cache_read)))
                .collect(),
        )
    }

    pub fn from_config(config: &Config) -> Prices {
        let mut prices = Prices::defaults();
        let Value::Object(map) = config.section("pricing") else {
            return prices;
        };
        let entries = map
            .iter()
            .filter(|(key, entry)| !key.starts_with('_') && entry.is_object());
        for (key, entry) in entries {
            let price = prices.overridden(key, entry);
            prices.0.retain(|(known, _)| known != key);
            prices.0.push((key.clone(), price));
        }
        prices
    }

    /// One "pricing" entry over the built-in price of the same model: fields left out keep it,
    /// except a new input price, which also moves the cache-read price to a tenth of it.
    fn overridden(&self, key: &str, entry: &Value) -> Price {
        let field = |name: &str| entry.get(name).and_then(Value::as_f64);
        let base = self.find(key).cloned();
        let input = field("input").or(base.as_ref().map(|b| b.input)).unwrap_or(0.0);
        let output = field("output").or(base.as_ref().map(|b| b.output)).unwrap_or(0.0);
        let read = field("cache_read")
            .or(base.as_ref().filter(|_| field("input").is_none()).map(|b| b.cache_read))
            .unwrap_or(input * CACHE_READ_SHARE);
        let mut price = Price::new(input, output, read);
        price.cache_5m = field("cache_write_5m").unwrap_or(price.cache_5m);
        price.cache_1h = field("cache_write_1h").unwrap_or(price.cache_1h);
        price
    }

    pub fn find(&self, model: &str) -> Option<&Price> {
        let model = model.to_lowercase();
        self.0
            .iter()
            .filter(|(key, _)| model.contains(&key.to_lowercase()))
            .max_by_key(|(key, _)| key.len())
            .map(|(_, price)| price)
    }

    /// USD; 0 for a model without a price.
    pub fn cost(&self, model: &str, tokens: &Tokens) -> f64 {
        let Some(price) = self.find(model) else { return 0.0 };
        let usd = |count: u64, per_million: f64| count as f64 * per_million / PER_MILLION;
        usd(tokens.input, price.input)
            + usd(tokens.output, price.output)
            + usd(tokens.cache_read, price.cache_read)
            + usd(tokens.cache_5m, price.cache_5m)
            + usd(tokens.cache_1h, price.cache_1h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn prices_by_longest_match_and_config() {
        let prices = Prices::defaults();
        let tokens = Tokens {
            input: 1_000_000,
            output: 1_000_000,
            cache_read: 1_000_000,
            cache_5m: 0,
            cache_1h: 1_000_000,
        };
        assert!((prices.cost("claude-opus-5-5", &tokens) - (4.0 + 20.0 + 0.2 + 8.0)).abs() < 1e-9);
        assert!(
            (prices.cost(
                "claude-opus-6",
                &Tokens {
                    output: 1_000_000,
                    ..Default::default()
                }
            ) - 25.0)
                .abs()
                < 1e-9
        );
        assert_eq!(prices.cost("gpt-x", &tokens), 0.0);
        let config = Config::new(
            json!({"pricing": {"_comment": "x", "claude-opus-5-5": {"output": 30}, "local": {"input": 1}}}),
        );
        let prices = Prices::from_config(&config);
        assert_eq!(
            prices.find("claude-opus-5-5").map(|x| (x.input, x.output)),
            Some((4.0, 30.0))
        );
        assert_eq!(prices.find("my-local-model").map(|x| x.cache_read), Some(0.1));
    }
}

//! `achaja claude stats`: the statistics in a few sentences for Achaja to say (Polish, like the
//! other session tools), and the printed table behind them.

use super::stats::{Stats, Totals};

const MILLION: f64 = 1_000_000.0;
const THOUSAND: f64 = 1000.0;

fn tokens(count: u64) -> String {
    let amount = count as f64;
    if amount >= MILLION {
        format!("{:.1} mln", amount / MILLION).replace('.', ",")
    } else if amount >= THOUSAND {
        format!("{} tys.", (amount / THOUSAND).round())
    } else {
        count.to_string()
    }
}

/// "1 uruchomienie", "3 uruchomienia", "5 uruchomień" (Polish plural forms).
pub fn runs(count: u64) -> String {
    let few = (2..=4).contains(&(count % 10)) && !(12..=14).contains(&(count % 100));
    let word = if count == 1 {
        "uruchomienie"
    } else if few {
        "uruchomienia"
    } else {
        "uruchomień"
    };
    format!("{count} {word}")
}

fn usd(amount: f64) -> String {
    format!("{amount:.2} USD").replace('.', ",")
}

fn sentence(label: &str, totals: &Totals) -> String {
    if totals.count == 0 {
        return format!("{label}: brak zapisanej pracy.");
    }
    let errors = if totals.errors > 0 {
        format!(", w tym {} z błędem", totals.errors)
    } else {
        String::new()
    };
    let time = if totals.avg_ms > 0 {
        format!(", średni czas odpowiedzi {:.0} s", totals.avg_ms as f64 / 1000.0)
    } else {
        String::new()
    };
    format!(
        "{label}: {}{errors}, {} tokenów, szacunkowo {} w cenach API{time}.",
        runs(totals.count),
        tokens(totals.tokens.total()),
        usd(totals.cost)
    )
}

/// Today, the week and the most expensive item of the week.
pub fn summary(stats: &Stats) -> String {
    let mut parts = vec![
        sentence("Dzisiaj", &stats.today),
        sentence("Ostatnie 7 dni", &stats.week),
    ];
    if let Some(top) = stats.top.first().filter(|top| top.cost > 0.0) {
        let what = match top.kind.as_str() {
            "job" => format!("zadanie w tle {}", top.name),
            "agent" => format!("agent projektu {}", top.name),
            "mail" => format!("sortowanie poczty ({})", top.name),
            "phone" => format!("powiadomienia na telefon ({})", top.name),
            _ => "rozmowa z Achają".to_string(),
        };
        parts.push(format!("Najdroższe w tym tygodniu: {what}, {}.", usd(top.cost)));
    }
    parts.push("To szacunek: plan Claude to abonament, a nie płatność za tokeny.".into());
    parts.join(" ")
}

/// The full table for the screen (`--details`).
pub fn details(stats: &Stats) -> String {
    let mut out = vec![summary(stats), String::new(), "Rodzaj / model (7 dni):".into()];
    for row in stats.kinds.iter().chain(stats.models.iter()) {
        out.push(format!(
            "  {:<28} {:>4}x  błędy {:>2}  {:>10} tok.  {:>12}  śr. {:.1} s",
            row.key,
            row.count,
            row.errors,
            tokens(row.tokens),
            usd(row.cost),
            row.avg_ms as f64 / 1000.0
        ));
    }
    out.push(String::new());
    out.push("Dni:".into());
    for day in &stats.days {
        out.push(format!(
            "  {}  {:>4}x  {:>10} tok.  {}",
            day.date,
            day.count,
            tokens(day.tokens),
            usd(day.cost)
        ));
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speaks_counts_and_cost() {
        let mut stats = Stats::default();
        assert!(summary(&stats).starts_with("Dzisiaj: brak zapisanej pracy."));
        stats.today = Totals {
            count: 3,
            errors: 1,
            cost: 1.234,
            avg_ms: 4200,
            ..Default::default()
        };
        stats.today.tokens.output = 2_500_000;
        let text = summary(&stats);
        assert!(
            text.contains("3 uruchomienia, w tym 1 z błędem, 2,5 mln tokenów, szacunkowo 1,23 USD"),
            "{text}"
        );
        assert!(text.contains("średni czas odpowiedzi 4 s"));
        assert!(details(&stats).contains("Dni:"));
        assert_eq!(
            [runs(1), runs(3), runs(5), runs(12), runs(22)].join("|"),
            "1 uruchomienie|3 uruchomienia|5 uruchomień|12 uruchomień|22 uruchomienia"
        );
    }
}

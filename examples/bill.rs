//! What a list of tools costs together. One tool and its number of people per pair:
//! `cargo run --example bill -- calendly 7 hubspot 3`
use std::collections::BTreeMap;

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let client = skip_the_rest::Client::new();
    let mut sums: BTreeMap<String, f64> = BTreeMap::new();
    for pair in words.chunks(2) {
        let people = pair.get(1).and_then(|n| n.parse().ok()).unwrap_or(1);
        match client.cost(&pair[0], people) {
            Ok(answer) => {
                let seen = answer.costs.seen_at.first().map_or("", |s| s.seen.as_str());
                println!("{:<20} {:>4}  {}  (seen {seen})", answer.name, people, answer.costs.says);
                if let (Some(sum), Some(currency)) = (answer.costs.a_month, answer.costs.currency) {
                    *sums.entry(currency).or_default() += sum;
                }
            }
            Err(error) => eprintln!("{}: {error}", pair[0]),
        }
    }
    // Nothing is converted, so there is one sum for each currency.
    for (currency, sum) in sums {
        println!("together {sum:.2} {currency} a month");
    }
}

//! What online software costs for a team of a given size, with the maker's own page behind each price.
//!
//! A small blocking client for the free API of [Skip The Rest](https://skiptherest.com), a software
//! directory that reads the prices makers publish. No key and no account. The API takes 120 requests
//! a minute.
//!
//! ```no_run
//! let answer = skip_the_rest::Client::new().cost("calendly", 7)?;
//! println!("{}: {}", answer.name, answer.costs.says);
//! for source in &answer.costs.seen_at {
//!     println!("seen on {} at {}", source.seen, source.page);
//! }
//! # Ok::<(), skip_the_rest::Error>(())
//! ```
//!
//! Prices change. [`Source::seen`] is the day on which a price was last seen on its maker's page: pass
//! it on together with the price.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{fmt, time::Duration};

const API: &str = "https://skiptherest.com/api";

/// Asks the API. Cheap to clone; clones share their connections.
#[derive(Debug, Clone)]
pub struct Client {
    agent: ureq::Agent,
    base: String,
}

/// How the team wants to pay. Without a choice each price is the one by the month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pay {
    /// Whatever costs least over a year, a year at once included.
    Year,
    /// Only what can be stopped any month.
    Month,
}

/// The answer to [`Client::cost`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Cost {
    /// The tool's name in the API.
    pub tool: String,
    /// The tool's name as people know it.
    pub name: String,
    /// The page about it, for the same number of people.
    pub page: String,
    /// What it costs.
    pub costs: Price,
    /// The same for smaller and larger teams, in words.
    #[serde(default)]
    pub with_more_or_less: Vec<Step>,
}

/// A price for one team.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Price {
    /// The price in words. Also "free", "on request" or "not known".
    pub says: String,
    /// The sum for a month, when it is known.
    pub a_month: Option<f64>,
    /// The sum for a year, when it is known.
    pub a_year: Option<f64>,
    /// The amount, for something that is paid once.
    pub once: Option<f64>,
    /// The currency the maker asks for, such as `usd`. Nothing is converted.
    pub currency: Option<String>,
    /// The plan that a team of this size needs.
    pub plan: Option<String>,
    /// How the sum is made.
    pub how: Option<String>,
    /// The maker's pages behind the price.
    #[serde(default)]
    pub seen_at: Vec<Source>,
}

/// A page of the maker that shows a price.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Source {
    /// Its address.
    pub page: String,
    /// The words there.
    pub words: Option<String>,
    /// The day on which they were last seen, as `2026-12-27`.
    pub seen: String,
}

/// The price for a smaller or larger team.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Step {
    /// The size of the team, such as `20 people`.
    #[serde(rename = "for")]
    pub team: String,
    /// The price in words.
    pub costs: String,
    /// The plan that size needs.
    pub plan: Option<String>,
}

/// Something that changed at a tool: a price, a plan, a limit, or the tool stopped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Change {
    /// The day, as `2026-12-27`.
    pub day: String,
    /// The tool's name in the API.
    pub tool: String,
    /// The tool's name as people know it.
    pub name: Option<String>,
    /// What kind of change.
    pub what: Option<String>,
    /// The change in words.
    pub says: String,
    /// How it was.
    pub was: Option<String>,
    /// How it is now.
    pub now: Option<String>,
    /// Whether it costs more than before.
    pub dearer: Option<bool>,
}

/// A kind of software that the API covers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kind {
    /// Its name in the API.
    pub kind: String,
    /// Its name as people know it.
    pub name: String,
    /// How many tools of this kind there are.
    pub tools: u32,
    /// The page with all of them.
    pub page: Option<String>,
}

/// What went wrong.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The API said no, in its own words: a tool it doesn't have, for instance.
    Api {
        /// The HTTP status.
        status: u16,
        /// The reason, as the API gives it.
        says: String,
    },
    /// The API couldn't be reached, or its answer couldn't be read.
    Http(ureq::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Api { status, says } => write!(f, "skiptherest.com answered {status}: {says}"),
            Error::Http(error) => write!(f, "couldn't ask skiptherest.com: {error}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Http(error) => Some(error),
            Error::Api { .. } => None,
        }
    }
}

impl From<ureq::Error> for Error {
    fn from(error: ureq::Error) -> Self {
        Error::Http(error)
    }
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}

impl Client {
    /// A client that waits at most 30 seconds for an answer.
    pub fn new() -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            .user_agent(concat!("skip-the-rest-rs/", env!("CARGO_PKG_VERSION")))
            .http_status_as_error(false)
            .build()
            .into();
        Client { agent, base: API.into() }
    }

    /// What `tool` costs for so many people. `tool` is its name, or the address of its site.
    pub fn cost(&self, tool: &str, people: u32) -> Result<Cost, Error> {
        self.ask("cost", &[("tool", tool), ("people", &people.to_string())])
    }

    /// As [`cost`](Self::cost), for a team that already knows how it wants to pay.
    pub fn cost_paid(&self, tool: &str, people: u32, pay: Pay) -> Result<Cost, Error> {
        let pay = match pay {
            Pay::Year => "year",
            Pay::Month => "month",
        };
        self.ask("cost", &[("tool", tool), ("people", &people.to_string()), ("pay", pay)])
    }

    /// What changed at one tool since a day such as `2026-12-01`.
    pub fn changes(&self, tool: &str, since: &str) -> Result<Vec<Change>, Error> {
        #[derive(Deserialize)]
        struct Answer {
            changes: Vec<Change>,
        }
        Ok(self.ask::<Answer>("changed", &[("tool", tool), ("since", since)])?.changes)
    }

    /// The kinds of software that the API covers.
    pub fn kinds(&self) -> Result<Vec<Kind>, Error> {
        #[derive(Deserialize)]
        struct Answer {
            kinds: Vec<Kind>,
        }
        Ok(self.ask::<Answer>("kinds", &[])?.kinds)
    }

    fn ask<T: DeserializeOwned>(&self, path: &str, query: &[(&str, &str)]) -> Result<T, Error> {
        let mut answer = self
            .agent
            .get(format!("{}/{path}", self.base))
            .query_pairs(query.iter().copied())
            .call()?;
        let status = answer.status();
        if status.is_success() {
            return Ok(answer.body_mut().read_json()?);
        }
        let text = answer.body_mut().read_to_string().unwrap_or_default();
        Err(Error::Api { status: status.as_u16(), says: reason(&text) })
    }
}

/// The `error` of an answer, or what the answer says when it isn't JSON.
fn reason(text: &str) -> String {
    serde_json::from_str::<serde_json::Value>(text)
        .ok()
        .and_then(|v| v["error"].as_str().map(str::to_owned))
        .unwrap_or_else(|| text.chars().take(200).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };

    /// Answers one request on this machine, and hands back what was asked.
    fn once(status: &'static str, body: &'static str) -> (Client, std::thread::JoinHandle<String>) {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut client = Client::new();
        client.base = format!("http://{}/api", server.local_addr().unwrap());
        let asked = std::thread::spawn(move || {
            let (mut stream, _) = server.accept().unwrap();
            let mut buffer = [0; 4096];
            let n = stream.read(&mut buffer).unwrap();
            write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
            String::from_utf8_lossy(&buffer[..n]).lines().next().unwrap().to_owned()
        });
        (client, asked)
    }

    #[test]
    fn a_price_with_its_source() {
        let (client, asked) = once(
            "200 OK",
            r#"{"tool":"acme","name":"Acme","page":"https://skiptherest.com/tools/acme?people=7","for":"7 people","costs":{"says":"$84 a month","a_month":84,"a_year":1008,"currency":"usd","plan":"Standard","how":"7 people at $12 a month.","seen_at":[{"page":"https://acme.test/pricing","words":"$12 /seat/mo","seen":"2026-12-27"}]},"with_more_or_less":[{"for":"1 person","costs":"free","plan":"Free"}]}"#,
        );
        let cost = client.cost_paid("acme & co", 7, Pay::Year).unwrap();
        assert_eq!(cost.costs.a_month, Some(84.0));
        assert_eq!(cost.costs.seen_at[0].seen, "2026-12-27");
        assert_eq!(cost.with_more_or_less[0].team, "1 person");
        let asked = asked.join().unwrap();
        assert!(asked.contains("people=7") && asked.contains("pay=year"), "{asked}");
        assert!(!asked.contains("acme & co"), "the name has to be escaped: {asked}");
    }

    #[test]
    fn a_price_on_request_has_no_sum() {
        let (client, _) = once(
            "200 OK",
            r#"{"tool":"acme","name":"Acme","page":"https://skiptherest.com/tools/acme","costs":{"says":"on request"}}"#,
        );
        let cost = client.cost("acme", 7).unwrap();
        assert_eq!(cost.costs.says, "on request");
        assert_eq!(cost.costs.a_month, None);
        assert!(cost.costs.seen_at.is_empty());
    }

    #[test]
    fn an_unknown_tool_says_so() {
        let (client, _) = once("404 Not Found", r#"{"error":"We don't have it."}"#);
        match client.cost("nope", 1) {
            Err(Error::Api { status: 404, says }) => assert_eq!(says, "We don't have it."),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn changes() {
        let (client, asked) = once(
            "200 OK",
            r#"{"since":"2026-12-01","changes":[{"day":"2026-12-20","tool":"acme","name":"Acme","what":"price","says":"Standard went from $10 to $12","was":"$10","now":"$12","dearer":true}]}"#,
        );
        let changes = client.changes("acme", "2026-12-01").unwrap();
        assert_eq!(changes[0].dearer, Some(true));
        assert!(asked.join().unwrap().contains("since=2026-12-01"));
    }

    /// Asks the real API: `cargo test -- --ignored`
    #[test]
    #[ignore = "needs the network"]
    fn the_real_api() {
        let client = Client::new();
        assert!(client.kinds().unwrap().iter().any(|k| k.kind == "small-crm"));
        let cost = client.cost("calendly", 7).unwrap();
        assert!(cost.costs.a_month.unwrap() > 0.0);
        assert!(!cost.costs.seen_at.is_empty());
        client.changes("calendly", "2026-12-01").unwrap();
        assert!(matches!(client.cost("calendlyy", 7), Err(Error::Api { status: 404, .. })));
    }
}

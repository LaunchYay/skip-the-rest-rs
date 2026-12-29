# skip-the-rest

What online software costs for a team of a given size, with the maker's own page behind each price.

This crate asks the free API of [Skip The Rest](https://skiptherest.com), a software directory that reads the prices makers publish. No key and no account.

```rust
let answer = skip_the_rest::Client::new().cost("calendly", 7)?;
println!("{}: {}", answer.name, answer.costs.says);
for source in &answer.costs.seen_at {
    println!("seen on {} at {}", source.seen, source.page);
}
```

- `cost(tool, people)`: the plan a team of that size needs, the sum per month and per year, how the sum is made, and where it was seen. `tool` is its name or the address of its site.
- `cost_paid(tool, people, Pay::Year)`: the same, for whatever costs least over a year.
- `changes(tool, since)`: prices that went up or down, plans that came or went.
- `kinds()`: which [kinds of software](https://skiptherest.com/kinds) the API covers.

What a list of tools costs together:

```sh
cargo run --example bill -- calendly 7 hubspot 3
```

## Good to know

- It covers the software that small teams use, such as booking, CRM, help desks, invoicing and time tracking. A tool that isn't there gives an error that says so.
- `a_month` and `a_year` are `None` when a maker names no price. `says` tells you why.
- A price is in the currency its maker asks for. Nothing is converted.
- Prices change. `seen` is the day on which a price was last seen on its maker's page, so show that day with it.
- The API takes 120 requests a minute. The crate blocks, and doesn't retry by itself.
- What is sent: the name of the tool, the number of people and the version of this crate. The [privacy page](https://skiptherest.com/privacy) says what is kept.

The whole API: [skiptherest.com/api](https://skiptherest.com/api). For Python there is [skip-the-rest](https://pypi.org/project/skip-the-rest/), a command.

MIT licence.

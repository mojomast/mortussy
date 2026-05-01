# Mort

Mort is a Rust command-line tool for educational actuarial life-planning calculations. It turns life-table and present-value ideas into practical scenario estimates for life insurance, longevity, retirement ruin, annuities, and debt-vs-invest decisions.

> Educational actuarial estimate only; not financial, insurance, tax, legal, or medical advice.

## Features

- **Life insurance gap estimate** using a human-capital method: income replacement, debts, education goals, final expenses, savings, and existing coverage.
- **Survival percentiles** from a small embedded mortality model with age, sex, smoker, and general health/lifestyle multiplier inputs.
- **Retirement ruin simulation** with seedable Monte Carlo investment returns and stochastic lifespan sampling.
- **Life annuity present value** that discounts payments by both interest and survival probability.
- **Debt vs. invest comparison** using after-tax return assumptions and future-value comparison.

Mort intentionally uses a feasible, transparent model rather than pretending to replace an advisor or underwriter. Assumptions are rough and embedded; no external APIs are required.

## Install and build

```bash
cargo install --path .
```

For development:

```bash
cargo fmt
cargo test
cargo build --release
```

Run the release binary:

```bash
./target/release/mort --help
```

## Usage examples

### Life insurance gap

```bash
mort insurance \
  --age 38 \
  --income 120000 \
  --years 18 \
  --debts 350000 \
  --education 100000 \
  --final-expenses 20000 \
  --savings 50000 \
  --existing 250000 \
  --spouse-offset 20000
```

This reports the present value of income replacement, total survivor obligations, available resources, recommended total coverage, and additional coverage needed.

### Survival percentiles

```bash
mort survival --age 40 --sex female --step 10
mort survival --age 40 --sex male --smoker --health-multiplier 1.2
```

Output includes one-year mortality, expected remaining years, and approximate ages for 75%, 50%, 25%, and 10% survival probabilities.

### Retirement ruin simulation

```bash
mort ruin \
  --current-age 55 \
  --retirement-age 65 \
  --savings 800000 \
  --contribution 10000 \
  --spending 60000 \
  --expected-return 0.05 \
  --volatility 0.12 \
  --inflation 0.025 \
  --trials 1000 \
  --seed 123
```

The simulation reports the proportion of trials where wealth reaches zero before sampled death age, plus terminal wealth summaries and a deterministic stress scenario.

### Life annuity present value

```bash
mort annuity --age 65 --sex male --payment 30000 --discount 0.03
```

This compares a survival-weighted life annuity present value to a certain-payment present value over the same age range.

### Debt vs. invest

```bash
mort debt-invest --amount 25000 --debt-apr 0.06 --invest-return 0.08 --tax-rate 0.15 --years 12
```

This estimates the future value of guaranteed debt payoff versus expected investing and reports the difference.

## Model notes

- Mortality uses a compact Gompertz-Makeham-style annual mortality approximation with simple sex, smoking, and health multipliers.
- Retirement paths use a deterministic linear congruential generator and Box-Muller normal returns so scenarios are reproducible by seed.
- The life insurance calculation is a present-value gap estimate, not an underwriting quote.
- The annuity calculation values expected payments using survival probabilities from the embedded model.
- The debt-vs-invest comparison is simplified and does not model sequence risk, liquidity, changing rates, or itemized tax details.

## Testing

The project includes unit tests for core actuarial functions and integration tests for the CLI commands.

```bash
cargo test
```

## Repository layout

- `src/lib.rs` — core actuarial calculations and unit tests.
- `src/main.rs` — thin Clap-based CLI layer.
- `tests/cli.rs` — integration tests for command behavior.
- `README.md` — usage and model documentation.

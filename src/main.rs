use clap::{Parser, Subcommand, ValueEnum};
use mort::*;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliSex {
    Male,
    Female,
}

impl From<CliSex> for Sex {
    fn from(value: CliSex) -> Self {
        match value {
            CliSex::Male => Sex::Male,
            CliSex::Female => Sex::Female,
        }
    }
}

#[derive(Parser)]
#[command(name = "mort")]
#[command(
    version,
    about = "Actuarial science for life planning and financial risk"
)]
#[command(after_help = DISCLAIMER)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Estimate term life insurance need using a human-capital gap method.
    Insurance {
        /// Current age.
        #[arg(long, default_value_t = 40)]
        age: u8,
        /// Gross annual income to protect.
        #[arg(long)]
        income: f64,
        /// Years of income replacement needed, e.g. until youngest dependent is 22.
        #[arg(long, default_value_t = 20)]
        years: u8,
        /// Discount rate for present value, decimal form.
        #[arg(long, default_value_t = 0.03)]
        discount: f64,
        /// Mortgage and other debts to extinguish.
        #[arg(long, default_value_t = 0.0)]
        debts: f64,
        /// Education or dependent lump-sum funding goal.
        #[arg(long, default_value_t = 0.0)]
        education: f64,
        /// Final expenses and estate liquidity.
        #[arg(long, default_value_t = 15_000.0)]
        final_expenses: f64,
        /// Savings and liquid assets available to survivors.
        #[arg(long, default_value_t = 0.0)]
        savings: f64,
        /// Existing life insurance death benefit.
        #[arg(long, default_value_t = 0.0)]
        existing: f64,
        /// Annual income offset from spouse/partner/other sources.
        #[arg(long, default_value_t = 0.0)]
        spouse_offset: f64,
    },
    /// Produce survival percentiles from an embedded rough mortality model.
    Survival {
        /// Current age.
        #[arg(long)]
        age: u8,
        /// Sex for baseline mortality table.
        #[arg(long, value_enum)]
        sex: CliSex,
        /// Apply smoker mortality load.
        #[arg(long, default_value_t = false)]
        smoker: bool,
        /// General health/lifestyle multiplier; 0.8 healthier, 1.2 riskier.
        #[arg(long, default_value_t = 1.0)]
        health_multiplier: f64,
        /// Show every N years of the survival curve.
        #[arg(long, default_value_t = 10)]
        step: u8,
    },
    /// Simulate retirement ruin probability with seedable Monte Carlo returns and lifespan.
    Ruin {
        #[arg(long)]
        current_age: u8,
        #[arg(long, default_value_t = 65)]
        retirement_age: u8,
        #[arg(long)]
        savings: f64,
        #[arg(long, default_value_t = 0.0)]
        contribution: f64,
        #[arg(long)]
        spending: f64,
        #[arg(long, default_value_t = 0.05)]
        expected_return: f64,
        #[arg(long, default_value_t = 0.12)]
        volatility: f64,
        #[arg(long, default_value_t = 0.025)]
        inflation: f64,
        #[arg(long, default_value_t = 1000)]
        trials: u32,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long, value_enum, default_value_t = CliSex::Male)]
        sex: CliSex,
        #[arg(long, default_value_t = false)]
        smoker: bool,
        #[arg(long, default_value_t = 1.0)]
        health_multiplier: f64,
    },
    /// Value a survival-weighted life annuity.
    Annuity {
        #[arg(long)]
        age: u8,
        #[arg(long, value_enum)]
        sex: CliSex,
        #[arg(long)]
        payment: f64,
        #[arg(long, default_value_t = 0.03)]
        discount: f64,
        #[arg(long)]
        start_age: Option<u8>,
        #[arg(long, default_value_t = 105)]
        max_age: u8,
        #[arg(long, default_value_t = false)]
        smoker: bool,
        #[arg(long, default_value_t = 1.0)]
        health_multiplier: f64,
    },
    /// Compare paying debt against investing the same lump sum.
    DebtInvest {
        #[arg(long)]
        amount: f64,
        #[arg(long)]
        debt_apr: f64,
        #[arg(long)]
        invest_return: f64,
        #[arg(long, default_value_t = 0.0)]
        tax_rate: f64,
        #[arg(long, default_value_t = 10)]
        years: u32,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Insurance {
            age,
            income,
            years,
            discount,
            debts,
            education,
            final_expenses,
            savings,
            existing,
            spouse_offset,
        } => {
            let result = insurance_gap(InsuranceInput {
                age,
                annual_income: income,
                income_years: years,
                discount_rate: discount,
                debts,
                education_fund: education,
                final_expenses,
                savings,
                existing_insurance: existing,
                spouse_annual_income_offset: spouse_offset,
            });
            println!("Mort life insurance gap estimate");
            println!(
                "Current age: {age}; replacement horizon: {years} years; discount rate: {:.2}%",
                discount * 100.0
            );
            println!(
                "Income replacement PV: {}",
                format_money(result.income_replacement_pv)
            );
            println!(
                "Total survivor obligations: {}",
                format_money(result.obligations)
            );
            println!(
                "Available resources including existing insurance: {}",
                format_money(result.resources)
            );
            println!(
                "Recommended total coverage before existing policy: {}",
                format_money(result.recommended_coverage)
            );
            println!(
                "Additional coverage needed: {}",
                format_money(result.additional_needed)
            );
            println!("{DISCLAIMER}");
        }
        Commands::Survival {
            age,
            sex,
            smoker,
            health_multiplier,
            step,
        } => {
            let profile = MortalityProfile {
                age,
                sex: sex.into(),
                smoker,
                health_multiplier,
            };
            let summary = survival_summary(profile);
            println!("Mort survival summary");
            println!(
                "Profile: age {age}, sex {}, smoker {}, health multiplier {:.2}",
                profile.sex, smoker, health_multiplier
            );
            println!(
                "One-year death probability: {:.3}%",
                summary.one_year_death_probability * 100.0
            );
            println!(
                "Expected remaining years: {:.1}",
                summary.life_expectancy_years
            );
            println!(
                "Survival percentiles: 75% to age {}, 50% to age {}, 25% to age {}, 10% to age {}",
                summary.p75_age, summary.p50_age, summary.p25_age, summary.p10_age
            );
            println!("Curve:");
            let stride = step.max(1) as usize;
            for point in survival_curve(profile, 110).into_iter().step_by(stride) {
                println!(
                    "  age {:>3}: {:>6.2}% alive",
                    point.age,
                    point.survival_probability * 100.0
                );
            }
            println!("{DISCLAIMER}");
        }
        Commands::Ruin {
            current_age,
            retirement_age,
            savings,
            contribution,
            spending,
            expected_return,
            volatility,
            inflation,
            trials,
            seed,
            sex,
            smoker,
            health_multiplier,
        } => {
            let input = RetirementInput {
                current_age,
                retirement_age,
                initial_savings: savings,
                annual_contribution: contribution,
                annual_spending: spending,
                expected_return,
                volatility,
                inflation,
                trials,
                seed,
                profile: MortalityProfile {
                    age: current_age,
                    sex: sex.into(),
                    smoker,
                    health_multiplier,
                },
            };
            let result = retirement_simulation(input);
            println!("Mort retirement ruin simulation");
            println!(
                "Trials: {}; seed: {}; return {:.2}% ± {:.2}%; inflation {:.2}%",
                result.trials,
                seed,
                expected_return * 100.0,
                volatility * 100.0,
                inflation * 100.0
            );
            println!(
                "Ruin probability: {:.1}% ({} / {})",
                result.ruin_probability * 100.0,
                result.ruin_count,
                result.trials
            );
            println!(
                "Median terminal wealth: {}",
                format_money(result.median_terminal_wealth)
            );
            println!(
                "10th percentile terminal wealth: {}",
                format_money(result.p10_terminal_wealth)
            );
            match result.deterministic_ruin_age {
                Some(age) => println!("Deterministic scenario runs out at age {age}"),
                None => println!(
                    "Deterministic terminal wealth to pessimistic lifespan: {}",
                    format_money(result.deterministic_terminal_wealth)
                ),
            }
            println!("{DISCLAIMER}");
        }
        Commands::Annuity {
            age,
            sex,
            payment,
            discount,
            start_age,
            max_age,
            smoker,
            health_multiplier,
        } => {
            let profile = MortalityProfile {
                age,
                sex: sex.into(),
                smoker,
                health_multiplier,
            };
            let start = start_age.unwrap_or(age);
            let result = life_annuity_present_value(profile, payment, discount, start, max_age);
            println!("Mort life annuity present value");
            println!(
                "Annual payment: {}; start age: {}; max age: {}; discount: {:.2}%",
                format_money(payment),
                start,
                max_age,
                discount * 100.0
            );
            println!(
                "Survival-weighted present value: {}",
                format_money(result.present_value)
            );
            println!(
                "Certain-payment present value over same ages: {}",
                format_money(result.certain_present_value)
            );
            println!(
                "Survival-weighted payment years: {:.1}",
                result.survival_weighted_years
            );
            println!("{DISCLAIMER}");
        }
        Commands::DebtInvest {
            amount,
            debt_apr,
            invest_return,
            tax_rate,
            years,
        } => {
            let result = debt_vs_invest(amount, debt_apr, invest_return, tax_rate, years);
            println!("Mort debt vs invest comparison");
            println!(
                "Amount: {}; horizon: {years} years; tax rate: {:.2}%",
                format_money(amount),
                tax_rate * 100.0
            );
            println!(
                "Debt payoff guaranteed future value: {}",
                format_money(result.debt_payoff_future_value)
            );
            println!(
                "Investment expected future value: {}",
                format_money(result.invest_expected_future_value)
            );
            println!(
                "Invest minus debt payoff: {}",
                format_money(result.difference_invest_minus_debt)
            );
            println!(
                "Break-even nominal investment return before tax: {:.2}%",
                result.break_even_invest_return * 100.0
            );
            println!("{DISCLAIMER}");
        }
    }
}

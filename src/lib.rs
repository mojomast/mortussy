use std::fmt;

pub const DISCLAIMER: &str =
    "Educational actuarial estimate only; not financial, insurance, tax, legal, or medical advice.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sex {
    Female,
    Male,
}

impl std::str::FromStr for Sex {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "f" | "female" | "woman" => Ok(Sex::Female),
            "m" | "male" | "man" => Ok(Sex::Male),
            _ => Err(format!("unknown sex '{s}', use male or female")),
        }
    }
}

impl fmt::Display for Sex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Sex::Female => write!(f, "female"),
            Sex::Male => write!(f, "male"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MortalityProfile {
    pub age: u8,
    pub sex: Sex,
    pub smoker: bool,
    pub health_multiplier: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct SurvivalPoint {
    pub age: u8,
    pub survival_probability: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct SurvivalSummary {
    pub p75_age: u8,
    pub p50_age: u8,
    pub p25_age: u8,
    pub p10_age: u8,
    pub life_expectancy_years: f64,
    pub one_year_death_probability: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct InsuranceInput {
    pub age: u8,
    pub annual_income: f64,
    pub income_years: u8,
    pub discount_rate: f64,
    pub debts: f64,
    pub education_fund: f64,
    pub final_expenses: f64,
    pub savings: f64,
    pub existing_insurance: f64,
    pub spouse_annual_income_offset: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct InsuranceGap {
    pub income_replacement_pv: f64,
    pub obligations: f64,
    pub resources: f64,
    pub recommended_coverage: f64,
    pub additional_needed: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct RetirementInput {
    pub current_age: u8,
    pub retirement_age: u8,
    pub initial_savings: f64,
    pub annual_contribution: f64,
    pub annual_spending: f64,
    pub expected_return: f64,
    pub volatility: f64,
    pub inflation: f64,
    pub trials: u32,
    pub seed: u64,
    pub profile: MortalityProfile,
}

#[derive(Debug, Clone, Copy)]
pub struct RetirementResult {
    pub trials: u32,
    pub ruin_count: u32,
    pub ruin_probability: f64,
    pub median_terminal_wealth: f64,
    pub p10_terminal_wealth: f64,
    pub deterministic_terminal_wealth: f64,
    pub deterministic_ruin_age: Option<u8>,
}

#[derive(Debug, Clone, Copy)]
pub struct AnnuityResult {
    pub present_value: f64,
    pub certain_present_value: f64,
    pub survival_weighted_years: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct DebtInvestResult {
    pub debt_payoff_future_value: f64,
    pub invest_expected_future_value: f64,
    pub difference_invest_minus_debt: f64,
    pub break_even_invest_return: f64,
}

pub fn clamp_probability(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x.clamp(0.0, 1.0)
    }
}

pub fn annual_mortality_qx(age: u8, sex: Sex, smoker: bool, health_multiplier: f64) -> f64 {
    // Educational approximation calibrated to produce plausible adult longevity
    // curves without shipping licensed actuarial tables. Values are rough male
    // annual death probabilities at anchor ages; female rates receive a modest
    // longevity discount below. Linear interpolation keeps the model explainable
    // and deterministic for CLI demos.
    const MALE_QX_ANCHORS: &[(u8, f64)] = &[
        (0, 0.0050),
        (10, 0.00010),
        (20, 0.00075),
        (30, 0.00100),
        (40, 0.00170),
        (50, 0.00450),
        (60, 0.01050),
        (70, 0.02400),
        (80, 0.06000),
        (90, 0.15500),
        (100, 0.33000),
        (110, 0.60000),
        (120, 0.85000),
    ];

    let a = age as f64;
    let mut base = MALE_QX_ANCHORS.last().unwrap().1;
    for pair in MALE_QX_ANCHORS.windows(2) {
        let (a0, q0) = pair[0];
        let (a1, q1) = pair[1];
        if age >= a0 && age <= a1 {
            let span = (a1 - a0).max(1) as f64;
            let t = (a - a0 as f64) / span;
            base = q0 + (q1 - q0) * t;
            break;
        }
    }

    let sex_factor = match sex {
        Sex::Female => 0.72,
        Sex::Male => 1.0,
    };
    let smoker_factor = if smoker { 1.85 } else { 1.0 };
    let qx = base * sex_factor * smoker_factor * health_multiplier.max(0.25);
    clamp_probability(qx.min(0.85))
}

pub fn survival_curve(profile: MortalityProfile, max_age: u8) -> Vec<SurvivalPoint> {
    let mut curve = Vec::new();
    let mut survival = 1.0;
    curve.push(SurvivalPoint {
        age: profile.age,
        survival_probability: survival,
    });
    for age in profile.age..max_age {
        let qx = annual_mortality_qx(age, profile.sex, profile.smoker, profile.health_multiplier);
        survival *= 1.0 - qx;
        curve.push(SurvivalPoint {
            age: age.saturating_add(1),
            survival_probability: survival,
        });
        if survival < 0.0001 {
            break;
        }
    }
    curve
}

pub fn percentile_age(curve: &[SurvivalPoint], percentile: f64) -> u8 {
    let target = clamp_probability(percentile);
    curve
        .iter()
        .find(|p| p.survival_probability <= target)
        .map(|p| p.age)
        .unwrap_or_else(|| curve.last().map(|p| p.age).unwrap_or(0))
}

pub fn survival_summary(profile: MortalityProfile) -> SurvivalSummary {
    let curve = survival_curve(profile, 120);
    let mut expected = 0.0;
    for w in curve.windows(2) {
        expected += w[0].survival_probability;
    }
    SurvivalSummary {
        p75_age: percentile_age(&curve, 0.75),
        p50_age: percentile_age(&curve, 0.50),
        p25_age: percentile_age(&curve, 0.25),
        p10_age: percentile_age(&curve, 0.10),
        life_expectancy_years: expected,
        one_year_death_probability: annual_mortality_qx(
            profile.age,
            profile.sex,
            profile.smoker,
            profile.health_multiplier,
        ),
    }
}

pub fn present_value_annuity(payment: f64, years: u32, rate: f64, due: bool) -> f64 {
    if years == 0 || payment <= 0.0 {
        return 0.0;
    }
    let mut pv = 0.0;
    for t in 0..years {
        let exponent = if due { t as f64 } else { (t + 1) as f64 };
        pv += payment / (1.0 + rate).powf(exponent);
    }
    pv
}

pub fn insurance_gap(input: InsuranceInput) -> InsuranceGap {
    let annual_need = (input.annual_income - input.spouse_annual_income_offset).max(0.0);
    let income_replacement_pv = present_value_annuity(
        annual_need,
        input.income_years as u32,
        input.discount_rate,
        false,
    );
    let obligations = input.debts.max(0.0)
        + input.education_fund.max(0.0)
        + input.final_expenses.max(0.0)
        + income_replacement_pv;
    let resources = input.savings.max(0.0) + input.existing_insurance.max(0.0);
    let recommended_coverage = (obligations - input.savings.max(0.0)).max(0.0);
    let additional_needed = (obligations - resources).max(0.0);
    InsuranceGap {
        income_replacement_pv,
        obligations,
        resources,
        recommended_coverage,
        additional_needed,
    }
}

#[derive(Clone, Copy)]
struct Lcg {
    state: u64,
}

impl Lcg {
    fn new(seed: u64) -> Self {
        Self { state: seed.max(1) }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.state
    }

    fn next_f64(&mut self) -> f64 {
        let x = self.next_u64() >> 11;
        (x as f64) / ((1u64 << 53) as f64)
    }

    fn normal(&mut self) -> f64 {
        let u1 = self.next_f64().max(1e-12);
        let u2 = self.next_f64();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

pub fn sample_lifespan(profile: MortalityProfile, rng_seed: u64) -> u8 {
    let mut rng = Lcg::new(rng_seed);
    for age in profile.age..=120 {
        let qx = annual_mortality_qx(age, profile.sex, profile.smoker, profile.health_multiplier);
        if rng.next_f64() < qx || age == 120 {
            return age;
        }
    }
    120
}

fn simulate_path_until_death(
    input: &RetirementInput,
    death_age: u8,
    stochastic: bool,
    rng: &mut Lcg,
) -> (bool, f64, Option<u8>) {
    let mut wealth = input.initial_savings.max(0.0);
    let mut spending = input.annual_spending.max(0.0);
    let mut ruin_age = None;
    for age in input.current_age..death_age {
        let ret = if stochastic {
            input.expected_return + input.volatility.max(0.0) * rng.normal()
        } else {
            input.expected_return
        };
        wealth *= 1.0 + ret.max(-0.95);
        if age < input.retirement_age {
            wealth += input.annual_contribution.max(0.0);
        } else {
            wealth -= spending;
            spending *= 1.0 + input.inflation.max(-0.50);
        }
        if wealth < 0.0 && ruin_age.is_none() {
            ruin_age = Some(age.saturating_add(1));
            wealth = 0.0;
        }
    }
    (ruin_age.is_some(), wealth, ruin_age)
}

pub fn retirement_simulation(input: RetirementInput) -> RetirementResult {
    let trials = input.trials.max(1);
    let mut rng = Lcg::new(input.seed);
    let mut terminals = Vec::with_capacity(trials as usize);
    let mut ruin_count = 0;
    for _ in 0..trials {
        let death_age = sample_lifespan(input.profile, rng.next_u64());
        let (ruined, terminal, _) = simulate_path_until_death(&input, death_age, true, &mut rng);
        if ruined {
            ruin_count += 1;
        }
        terminals.push(terminal);
    }
    terminals.sort_by(|a, b| a.total_cmp(b));
    let median_terminal_wealth = quantile_sorted(&terminals, 0.50);
    let p10_terminal_wealth = quantile_sorted(&terminals, 0.10);
    let deterministic_death_age = survival_summary(input.profile).p10_age;
    let (_, deterministic_terminal_wealth, deterministic_ruin_age) = simulate_path_until_death(
        &input,
        deterministic_death_age,
        false,
        &mut Lcg::new(input.seed),
    );
    RetirementResult {
        trials,
        ruin_count,
        ruin_probability: ruin_count as f64 / trials as f64,
        median_terminal_wealth,
        p10_terminal_wealth,
        deterministic_terminal_wealth,
        deterministic_ruin_age,
    }
}

fn quantile_sorted(values: &[f64], q: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let idx = ((values.len() - 1) as f64 * clamp_probability(q)).round() as usize;
    values[idx]
}

pub fn life_annuity_present_value(
    profile: MortalityProfile,
    annual_payment: f64,
    discount_rate: f64,
    start_age: u8,
    max_age: u8,
) -> AnnuityResult {
    let mut pv = 0.0;
    let mut certain_pv = 0.0;
    let mut survival_weighted_years = 0.0;
    let curve = survival_curve(profile, max_age);
    for point in curve
        .iter()
        .filter(|p| p.age >= start_age && p.age < max_age)
    {
        let t = (point.age - profile.age + 1) as f64;
        pv += annual_payment * point.survival_probability / (1.0 + discount_rate).powf(t);
        certain_pv += annual_payment / (1.0 + discount_rate).powf(t);
        survival_weighted_years += point.survival_probability;
    }
    AnnuityResult {
        present_value: pv,
        certain_present_value: certain_pv,
        survival_weighted_years,
    }
}

pub fn debt_vs_invest(
    amount: f64,
    debt_apr: f64,
    invest_return: f64,
    tax_rate: f64,
    years: u32,
) -> DebtInvestResult {
    let principal = amount.max(0.0);
    let after_tax_debt_return = debt_apr * (1.0 - tax_rate.clamp(0.0, 0.95));
    let after_tax_invest_return = invest_return * (1.0 - tax_rate.clamp(0.0, 0.95));
    let debt_payoff_future_value = principal * (1.0 + after_tax_debt_return).powf(years as f64);
    let invest_expected_future_value =
        principal * (1.0 + after_tax_invest_return).powf(years as f64);
    DebtInvestResult {
        debt_payoff_future_value,
        invest_expected_future_value,
        difference_invest_minus_debt: invest_expected_future_value - debt_payoff_future_value,
        break_even_invest_return: if (1.0 - tax_rate.clamp(0.0, 0.95)).abs() < f64::EPSILON {
            debt_apr
        } else {
            after_tax_debt_return / (1.0 - tax_rate.clamp(0.0, 0.95))
        },
    }
}

pub fn format_money(x: f64) -> String {
    let sign = if x < 0.0 { "-" } else { "" };
    let rounded = x.abs().round() as i64;
    let s = rounded.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    let formatted: String = out.chars().rev().collect();
    format!("{sign}${formatted}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn male_profile(age: u8) -> MortalityProfile {
        MortalityProfile {
            age,
            sex: Sex::Male,
            smoker: false,
            health_multiplier: 1.0,
        }
    }

    #[test]
    fn mortality_rises_with_age() {
        assert!(
            annual_mortality_qx(80, Sex::Male, false, 1.0)
                > annual_mortality_qx(30, Sex::Male, false, 1.0)
        );
    }

    #[test]
    fn smoker_has_higher_mortality() {
        assert!(
            annual_mortality_qx(50, Sex::Female, true, 1.0)
                > annual_mortality_qx(50, Sex::Female, false, 1.0)
        );
    }

    #[test]
    fn survival_curve_starts_at_one_and_declines() {
        let curve = survival_curve(male_profile(40), 90);
        assert_eq!(curve[0].survival_probability, 1.0);
        assert!(curve.last().unwrap().survival_probability < curve[1].survival_probability);
    }

    #[test]
    fn percentile_ages_are_ordered() {
        let s = survival_summary(male_profile(35));
        assert!(s.p75_age <= s.p50_age);
        assert!(s.p50_age <= s.p25_age);
        assert!(s.p25_age <= s.p10_age);
    }

    #[test]
    fn annuity_pv_matches_simple_zero_rate() {
        assert!((present_value_annuity(10.0, 5, 0.0, false) - 50.0).abs() < 1e-9);
    }

    #[test]
    fn insurance_gap_offsets_existing_resources() {
        let gap = insurance_gap(InsuranceInput {
            age: 40,
            annual_income: 100_000.0,
            income_years: 10,
            discount_rate: 0.03,
            debts: 200_000.0,
            education_fund: 50_000.0,
            final_expenses: 20_000.0,
            savings: 100_000.0,
            existing_insurance: 300_000.0,
            spouse_annual_income_offset: 20_000.0,
        });
        assert!(gap.obligations > gap.resources);
        assert!((gap.recommended_coverage - (gap.obligations - 100_000.0)).abs() < 1e-6);
    }

    #[test]
    fn sample_lifespan_is_bounded() {
        let age = sample_lifespan(male_profile(65), 42);
        assert!((65..=120).contains(&age));
    }

    #[test]
    fn retirement_simulation_is_seed_reproducible() {
        let input = RetirementInput {
            current_age: 45,
            retirement_age: 65,
            initial_savings: 300_000.0,
            annual_contribution: 15_000.0,
            annual_spending: 50_000.0,
            expected_return: 0.05,
            volatility: 0.10,
            inflation: 0.02,
            trials: 100,
            seed: 7,
            profile: male_profile(45),
        };
        let a = retirement_simulation(input);
        let b = retirement_simulation(input);
        assert_eq!(a.ruin_count, b.ruin_count);
        assert!((a.median_terminal_wealth - b.median_terminal_wealth).abs() < 1e-9);
    }

    #[test]
    fn annuity_life_pv_less_than_certain_pv() {
        let pv = life_annuity_present_value(male_profile(65), 10_000.0, 0.03, 65, 100);
        assert!(pv.present_value < pv.certain_present_value);
        assert!(pv.present_value > 0.0);
    }

    #[test]
    fn debt_vs_invest_prefers_higher_after_tax_return() {
        let r = debt_vs_invest(10_000.0, 0.04, 0.08, 0.0, 10);
        assert!(r.difference_invest_minus_debt > 0.0);
    }

    #[test]
    fn money_formatting_adds_commas() {
        assert_eq!(format_money(1234567.0), "$1,234,567");
    }

    #[test]
    fn female_life_expectancy_exceeds_male_with_same_inputs() {
        let f = survival_summary(MortalityProfile {
            age: 40,
            sex: Sex::Female,
            smoker: false,
            health_multiplier: 1.0,
        });
        let m = survival_summary(MortalityProfile {
            age: 40,
            sex: Sex::Male,
            smoker: false,
            health_multiplier: 1.0,
        });
        assert!(f.life_expectancy_years > m.life_expectancy_years);
    }
}

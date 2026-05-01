use assert_cmd::Command;
use predicates::str::contains;

#[test]
fn help_mentions_actuarial_cli() {
    let mut cmd = Command::cargo_bin("mort").unwrap();
    cmd.arg("--help");
    cmd.assert().success().stdout(contains("Actuarial science"));
}

#[test]
fn insurance_command_reports_additional_coverage() {
    let mut cmd = Command::cargo_bin("mort").unwrap();
    cmd.args([
        "insurance",
        "--age",
        "38",
        "--income",
        "120000",
        "--years",
        "18",
        "--debts",
        "350000",
        "--education",
        "100000",
        "--savings",
        "50000",
        "--existing",
        "250000",
    ]);
    cmd.assert()
        .success()
        .stdout(contains("Additional coverage needed"))
        .stdout(contains("Educational actuarial estimate"));
}

#[test]
fn survival_command_reports_percentiles() {
    let mut cmd = Command::cargo_bin("mort").unwrap();
    cmd.args(["survival", "--age", "40", "--sex", "female", "--step", "20"]);
    cmd.assert()
        .success()
        .stdout(contains("Survival percentiles"))
        .stdout(contains("50% to age"));
}

#[test]
fn ruin_command_is_seedable_and_reports_probability() {
    let mut cmd = Command::cargo_bin("mort").unwrap();
    cmd.args([
        "ruin",
        "--current-age",
        "55",
        "--retirement-age",
        "65",
        "--savings",
        "800000",
        "--contribution",
        "10000",
        "--spending",
        "60000",
        "--trials",
        "50",
        "--seed",
        "123",
    ]);
    cmd.assert()
        .success()
        .stdout(contains("Ruin probability"))
        .stdout(contains("Trials: 50; seed: 123"));
}

#[test]
fn annuity_command_reports_present_value() {
    let mut cmd = Command::cargo_bin("mort").unwrap();
    cmd.args([
        "annuity",
        "--age",
        "65",
        "--sex",
        "male",
        "--payment",
        "30000",
    ]);
    cmd.assert()
        .success()
        .stdout(contains("Survival-weighted present value"));
}

#[test]
fn debt_invest_command_reports_difference() {
    let mut cmd = Command::cargo_bin("mort").unwrap();
    cmd.args([
        "debt-invest",
        "--amount",
        "25000",
        "--debt-apr",
        "0.06",
        "--invest-return",
        "0.08",
        "--years",
        "12",
    ]);
    cmd.assert()
        .success()
        .stdout(contains("Invest minus debt payoff"));
}

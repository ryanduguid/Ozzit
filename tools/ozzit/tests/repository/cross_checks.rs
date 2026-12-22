// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Cross-check fixtures: synthetic cases with independently computed expected values.
//!
//! Each case is an Excel formula and the grid it should return, worked out here
//! from the rule the function implements rather than from the LAMBDA's own steps:
//! present values from the closed-form annuity factor, loan repayments from the
//! level-payment formula, the ATO ratios and rate lookup from the mirrors in
//! `benchmark_arithmetic`, and the variance and financial-year period functions
//! from their definitions with calendar dates, and the balancing adjustment from
//! ITAA 1997 s 40-285 and s 40-290(2) in the Act's own order, and Division 296 tax
//! from ITAA 1997 ss 296-40 and 296-45 and the Imposition Act's rates, and the
//! Division 7A loan schedule from ITAA 1936 s 109E, its interest worked in
//! segments between repayment dates over the days in the income year.
//!
//! The lease scenarios follow the patterns of the IFRS 16 illustrative examples
//! the AASB reproduces (Example 13, initial measurement and a change in lease
//! term at a revised rate; Example 14, a payment linked to an index remeasured at
//! an unchanged rate). Every input below is invented for these fixtures; none is
//! taken from those examples.
//!
//! The loan cases mirror what a public mortgage calculator and a published
//! Division 7A calculator compute, with inputs of our own. Neither site's terms
//! were found, so nothing is taken from them; their results are not
//! evidence here until a person enters the same inputs by hand and records the
//! outcome.
//!
//! `tools/tests/fixtures/cross-checks-cases.json` is this module's `cases()`, the
//! input `tools/excel_eval_formulas.ps1` reads. `cross-checks-results.json` is
//! what that native run returned against the committed workbook, retained by
//! `tools/excel_eval_formulas_verified.ps1`. Regenerate the cases with
//! `cargo test --manifest-path tools/ozzit/Cargo.toml --test repository
//! write_the_cases -- --ignored`, then rerun the native evaluation.
//!
//! Floats keep Python's types and text: an amount Python held as an integer is
//! written as one, and powers go through `powf`, the platform `pow` Python's
//! `**` calls.
use super::benchmark_arithmetic::{ato_labour, ato_turnover, rate_at_date};
use super::{almost_equal, read, read_sig, root, sha256};
use jiff::civil::Date;
use ozzit::common;
use ozzit::py::float_repr as r;
use ozzit::pyjson::{self, Json};
use std::collections::BTreeSet;
use std::fmt::Display;

const CASES: &str = "tools/tests/fixtures/cross-checks-cases.json";
const RESULTS: &str = "tools/tests/fixtures/cross-checks-results.json";

// Excel error values as excel_eval_formulas.ps1 writes them.
const NA: &str = "#ERR:-2146826246";
const VALUE: &str = "#ERR:-2146826273";
const DIV0: &str = "#ERR:-2146826281";
const NUM: &str = "#ERR:-2146826252";

type Case = (String, String, Json);

fn int(value: i64) -> Json {
    Json::Int(value.into())
}

fn float(value: f64) -> Json {
    Json::Float(value)
}

fn text(value: &str) -> Json {
    Json::Str(value.to_owned())
}

/// `[[a, b, ...]]`.
fn row(values: impl IntoIterator<Item = Json>) -> Json {
    Json::Array(vec![Json::Array(values.into_iter().collect())])
}

/// `[[a], [b], ...]`.
fn column(values: impl IntoIterator<Item = Json>) -> Json {
    Json::Array(
        values
            .into_iter()
            .map(|value| Json::Array(vec![value]))
            .collect(),
    )
}

fn one(value: Json) -> Json {
    row([value])
}

fn case(id: impl Into<String>, formula: impl Into<String>, expected: Json) -> Case {
    (id.into(), formula.into(), expected)
}

/// A JSON number as a float, the way Python's arithmetic reads an int or a float.
fn number(value: &Json) -> f64 {
    match value {
        Json::Float(value) => *value,
        Json::Int(value) => i64::try_from(value).expect("a small integer") as f64,
        other => panic!("{} is not a number", other.repr()),
    }
}

/// Present value of 1 a period for this many periods, paid in arrears.
fn annuity(rate: f64, periods: i64) -> f64 {
    if rate == 0.0 {
        periods as f64
    } else {
        (1.0 - (1.0 + rate).powf(-periods as f64)) / rate
    }
}

fn level_payment(principal: f64, rate: f64, periods: i64) -> f64 {
    principal / annuity(rate, periods)
}

/// Opening, payment, interest and closing rows for payments that follow interest.
fn unwind(mut opening: f64, payments: &[i64], rate: f64) -> Json {
    let mut rows: [Vec<Json>; 4] = Default::default();
    for &payment in payments {
        let interest = opening * rate;
        let closing = opening + interest - payment as f64;
        let values = [
            float(opening),
            int(payment),
            float(interest),
            float(closing),
        ];
        for (row, value) in rows.iter_mut().zip(values) {
            row.push(value);
        }
        opening = closing;
    }
    Json::Array(rows.into_iter().map(Json::Array).collect())
}

fn straight_line(cost: f64, periods: i64) -> Json {
    let charge = cost / periods as f64;
    Json::Array(vec![
        Json::Array(
            (0..periods)
                .map(|k| float(cost - charge * k as f64))
                .collect(),
        ),
        Json::Array(vec![float(charge); periods as usize]),
        Json::Array(
            (0..periods)
                .map(|k| float(cost - charge * (k + 1) as f64))
                .collect(),
        ),
    ])
}

/// AASB 16 para 39: the adjustment goes to the asset until it is nil, then to profit.
fn remeasure(
    revised_liability: f64,
    paid_now: f64,
    carrying_liability: f64,
    carrying_rou: f64,
) -> [f64; 4] {
    let adjustment = revised_liability + paid_now - carrying_liability;
    let asset = carrying_rou + adjustment;
    // Python's max(asset, 0.0) and min(asset, 0.0): the first argument wins a tie.
    let kept = if 0.0 > asset { 0.0 } else { asset };
    let excess = if 0.0 < asset { 0.0 } else { asset };
    [revised_liability, adjustment, kept, excess]
}

/// The Excel date serial: days since 30 December 1899.
fn serial(year: i16, month: i8, day: i8) -> i64 {
    (date(year, month, day) - date(1899, 12, 30))
        .get_days()
        .into()
}

fn date(year: i16, month: i8, day: i8) -> Date {
    Date::new(year, month, day).expect("a valid date")
}

fn level_row(amount: impl Display, count: i64) -> String {
    format!("SEQUENCE(1,{count},{amount},0)")
}

fn lease_cases() -> Vec<Case> {
    [
        lease_l1_l2_cases(),
        lease_l3_cases(),
        lease_remeasure_cases(),
    ]
    .concat()
}

fn lease_l1_l2_cases() -> Vec<Case> {
    // L1: 36 monthly payments of 2,400 in arrears at 0.5% a month.
    let (rate, pay, n) = (0.005, 2400, 36);
    let opening = pay as f64 * annuity(rate, n);
    let mut cases = vec![
        case(
            "lease_l1_liability",
            format!("=oz.LeaseLiabilityλ({},{})", level_row(pay, n), r(rate)),
            one(float(opening)),
        ),
        case(
            "lease_l1_schedule",
            format!("=oz.LeaseScheduleλ({},{})", level_row(pay, n), r(rate)),
            unwind(opening, &[pay; 36], rate),
        ),
    ];

    // L2: 12 quarterly payments of 7,500 in advance at 7% a year effective. The asset
    // adds the commencement payment and 3,000 of initial direct costs and deducts a
    // 1,200 incentive (the Example 13 part 1 pattern), then runs straight-line.
    let (rate_text, rate) = ("1.07^(1/4)-1", 1.07_f64.powf(0.25) - 1.0);
    let (pay, n) = (7500, 12);
    let liability = pay as f64 * annuity(rate, n - 1);
    let cost = liability + pay as f64 + 3000.0 - 1200.0;
    let l2 = format!("oz.LeaseLiabilityλ({},{rate_text},TRUE)", level_row(pay, n));
    cases.extend([
        case(
            "lease_l2_liability_in_advance",
            format!("={l2}"),
            one(float(liability)),
        ),
        case(
            "lease_l2_schedule_in_advance",
            format!("=oz.LeaseScheduleλ({},{rate_text},TRUE)", level_row(pay, n)),
            unwind(liability, &[pay; 11], rate),
        ),
        case(
            "lease_l2_rou",
            format!("=oz.ROUScheduleλ({l2}+{pay}+3000-1200,{n})"),
            straight_line(cost, n),
        ),
    ]);
    cases
}

fn lease_l3_cases() -> Vec<Case> {
    // L3: 7 annual payments of 18,000 in advance at 4.5%. At the start of year 4, before
    // that year's payment, an index moves from 112 to 118.72, so each remaining payment
    // becomes 19,080; the rate is unchanged (the Example 14 pattern).
    let (rate, pay, n) = (0.045, 18000, 7);
    let initial = pay as f64 * annuity(rate, n - 1);
    let cost = initial + pay as f64;
    let carrying = pay as f64 + pay as f64 * annuity(rate, 3); // 4 payments left, one due today
    let rou = cost * 4.0 / 7.0;
    let revised_pay = pay as f64 * 118.72 / 112.0;
    vec![
        case(
            "lease_l3_index_remeasure",
            format!(
                "=oz.LeaseRemeasureλ({},{},{},{},TRUE)",
                level_row(r(revised_pay), 4),
                r(rate),
                r(carrying),
                r(rou)
            ),
            column(
                remeasure(revised_pay * annuity(rate, 3), revised_pay, carrying, rou).map(float),
            ),
        ),
        case(
            "lease_l3_carrying_matches_schedule",
            format!(
                "=INDEX(oz.LeaseScheduleλ({},{},TRUE),4,3)",
                level_row(pay, n),
                r(rate)
            ),
            one(float(carrying - pay as f64)),
        ),
    ]
}

fn lease_remeasure_cases() -> Vec<Case> {
    // L4: 48 monthly payments of 3,100 in arrears at 0.45% a month. After 24 payments the
    // term extends by 12 months at 3,250 and the rate is revised to 0.52% (the Example 13
    // part 2 pattern); the asset then runs straight-line over the 36 months left.
    let (rate, pay, n) = (0.0045, 3100, 48);
    let cost = pay as f64 * annuity(rate, n);
    let carrying = pay as f64 * annuity(rate, 24);
    let rou = cost * 24.0 / 48.0;
    let new_rate = 0.0052;
    let revised = pay as f64 * annuity(new_rate, 24)
        + 3250.0 * annuity(new_rate, 12) / (1.0 + new_rate).powf(24.0);
    let l4 = remeasure(revised, 0.0, carrying, rou);
    let revised_payments = format!("HSTACK({},{})", level_row(pay, 24), level_row(3250, 12));
    // L5: payments fall far enough to exhaust the asset: 3 annual payments of 10,000 at
    // 6% against a carried liability of 50,000 and asset of 4,000.
    let l5 = 10000.0 * annuity(0.06, 3);
    vec![
        case(
            "lease_l4_term_remeasure",
            format!(
                "=oz.LeaseRemeasureλ({revised_payments},{},{},{})",
                r(new_rate),
                r(carrying),
                r(rou)
            ),
            column(l4.map(float)),
        ),
        case(
            "lease_l4_carrying_matches_schedule",
            format!(
                "=INDEX(oz.LeaseScheduleλ({},{}),4,24)",
                level_row(pay, n),
                r(rate)
            ),
            one(float(carrying)),
        ),
        case(
            "lease_l4_rou_after",
            format!("=oz.ROUScheduleλ({},36)", r(l4[2])),
            straight_line(l4[2], 36),
        ),
        case(
            "lease_l5_asset_exhausted",
            format!(
                "=oz.LeaseRemeasureλ({},0.06,50000,4000)",
                level_row(10000, 3)
            ),
            column(remeasure(l5, 0.0, 50000.0, 4000.0).map(float)),
        ),
    ]
}

fn loan_cases() -> Vec<Case> {
    [
        mortgage_cases(),
        division_7a_cases(),
        div7a_schedule_cases(),
    ]
    .concat()
}

fn mortgage_cases() -> Vec<Case> {
    let mut cases = vec![];
    // Monthly principal and interest loans. The same inputs can be entered in a mortgage calculator by hand.
    for (label, principal, apr, months) in
        [("m1", 600_000, 0.0624, 360), ("m2", 450_000, 0.0589, 300)]
    {
        let rate = apr / 12.0;
        let payment = level_payment(f64::from(principal), rate, months);
        let loan = format!(
            "oz.Amortiseλ({principal},{},{months},DATE(2026,11,1))",
            r(apr)
        );
        cases.extend([
            case(
                format!("loan_{label}_repayment"),
                format!("=INDEX({loan},4,1)"),
                one(float(-payment)),
            ),
            case(
                format!("loan_{label}_total_interest"),
                format!("=SUM(CHOOSEROWS({loan},3))"),
                one(float(payment * months as f64 - f64::from(principal))),
            ),
            case(
                format!("loan_{label}_first_interest"),
                format!("=INDEX({loan},3,1)"),
                one(float(f64::from(principal) * rate)),
            ),
            case(
                format!("loan_{label}_final_closing"),
                format!("=ROUND(INDEX({loan},5,{months}),6)"),
                one(float(0.0)),
            ),
        ]);
    }
    cases
}

fn division_7a_cases() -> Vec<Case> {
    let mut cases = vec![];
    // Annual level repayments, the shape of a Division 7A minimum yearly repayment, at
    // the ATO's 8.77% benchmark for 2026-27. No calculator output is recorded here.
    for (label, principal, years) in [("d1", 85_000, 7), ("d2", 240_000, 22)] {
        let payment = level_payment(f64::from(principal), 0.0877, years);
        let interest = f64::from(principal) * 0.0877;
        let loan = format!("oz.AmortiseBλ({principal},0.0877,{years},{years},1,12)");
        cases.extend([
            case(
                format!("loan_{label}_yearly_repayment"),
                format!("=INDEX({loan},3,1)"),
                one(float(payment)),
            ),
            case(
                format!("loan_{label}_first_interest"),
                format!("=INDEX({loan},2,1)"),
                one(float(interest)),
            ),
            case(
                format!("loan_{label}_first_principal"),
                format!("=INDEX({loan},5,1)"),
                one(float(payment - interest)),
            ),
            case(
                format!("loan_{label}_final_closing"),
                format!("=ROUND(INDEX({loan},4,{years}),6)"),
                one(float(0.0)),
            ),
        ]);
    }
    cases
}

/// The ATO's benchmark rates by the year an income year's 30 June falls in.
const DIV7A_RATES: [(i16, f64); 6] = [
    (2022, 0.0452),
    (2023, 0.0477),
    (2024, 0.0827),
    (2025, 0.0877),
    (2026, 0.0837),
    (2027, 0.0877),
];

/// The message for a loan with nothing left at the lodgment day.
const DIV7A_NO_LOAN: &str = "No amalgamated loan: none is left at the lodgment day, s 109E(3).";

/// A Division 7A loan schedule worked the way the ATO's calculator works it, one
/// balance a segment between repayment dates rather than day by day: ITAA 1936
/// s 109E(3) to (7), the minimum from the closed-form annuity factor. The rows are
/// year, opening, rate, remaining term, base, minimum, repayments, interest,
/// principal, shortfall and closing, until repaid or the first year with no rate.
/// Each balance's interest, the minimum and the closing balance are rounded half up to
/// the cent, where the calculator rounds them. The principal is not above the opening
/// balance: s 109E(7) works out the amount of the loan repaid.
/// Nothing left at the lodgment day is no amalgamated loan (s 109E(3)): a message.
fn div7a_schedule(
    loan: f64,
    loan_year: i16,
    term: i16,
    repayments: &[(Date, f64)],
    lodgment: Option<Date>,
    rates: &[(i16, f64)],
) -> Result<Json, &'static str> {
    let mut rows = vec![];
    let mut opening = loan;
    for k in 1..=term {
        let year = loan_year + k;
        let Some(&(_, rate)) = rates.iter().chain(&DIV7A_RATES).find(|(y, _)| *y == year) else {
            break;
        };
        if k > 1 && opening <= 0.0 {
            break;
        }
        let (start, end) = (date(year - 1, 7, 1), date(year, 6, 30));
        let pays = div7a_year_pays(repayments, start, end);
        let paid: f64 = pays.iter().map(|&(_, amount)| amount).sum();
        let early: f64 = pays
            .iter()
            .filter(|&&(day, _)| k == 1 && lodgment.is_some_and(|l| day < l))
            .map(|&(_, amount)| amount)
            .sum();
        let base = (opening - early).max(0.0);
        if k == 1 && base <= 0.0 {
            return Err(DIV7A_NO_LOAN);
        }
        let left = term - k + 1;
        let minimum = cent(base / annuity(rate, left.into()));
        let interest = div7a_interest(opening, rate, start, end, &pays);
        let principal = (paid - interest).max(0.0).min(opening);
        let closing = cent(opening - principal);
        rows.push(Json::Array(vec![
            int(year.into()),
            float(opening),
            float(rate),
            int(left.into()),
            float(base),
            float(minimum),
            float(paid),
            float(interest),
            float(principal),
            // s 109E(1)(b): no shortfall in a year that repays the loan.
            float(f64::from(u8::from(closing > 0.0)) * (minimum - paid).max(0.0)),
            float(closing),
        ]));
        opening = closing;
    }
    Ok(Json::Array(rows))
}

/// The repayments dated in one income year, in date order.
fn div7a_year_pays(repayments: &[(Date, f64)], start: Date, end: Date) -> Vec<(Date, f64)> {
    let mut pays: Vec<(Date, f64)> = repayments
        .iter()
        .copied()
        .filter(|(day, _)| (start..=end).contains(day))
        .collect();
    pays.sort_by_key(|&(day, _)| day);
    pays
}

/// A year's interest: each segment's days over the days in the income year, times the
/// rate and the segment's balance, rounded to the cent, as the calculator rounds each.
/// A repayment lowers the balance from its own date; the last segment ends on 30 June.
fn div7a_interest(opening: f64, rate: f64, start: Date, end: Date, pays: &[(Date, f64)]) -> f64 {
    let days = |from: Date, to: Date| f64::from((to - from).get_days());
    let year = days(start, end) + 1.0;
    let (mut owing, mut from, mut interest) = (opening, start, 0.0);
    for &(day, amount) in pays {
        interest += cent(days(from, day) / year * rate * owing.max(0.0));
        owing -= amount;
        from = day;
    }
    interest + cent((days(from, end) + 1.0) / year * rate * owing.max(0.0))
}

/// Excel's ROUND to the cent: the figure to 15 significant digits, as Excel holds it,
/// then half away from zero on those digits as an integer, so a product that should be
/// an exact half but lands a hair below it rounds up at any size (5,958,795.504999999
/// gives 5,958,795.51), whilst 1,017.424999726 stays below the half cent.
fn cent(x: f64) -> f64 {
    let digits = format!("{:.14e}", x.abs());
    let (mantissa, exponent) = digits.split_once('e').expect("an exponent");
    let whole: i128 = mantissa.replace('.', "").parse().expect("15 digits");
    // The digits are whole units of 10^(exponent - 14): cents from exponent - 12.
    let shift = exponent.parse::<i32>().expect("an exponent") - 12;
    if shift >= 0 {
        return x.signum() * digits.parse::<f64>().expect("a number");
    }
    let scale = 10_i128.pow(shift.unsigned_abs().min(30));
    let cents = ((whole + scale / 2) / scale) as f64;
    x.signum() * cents / 100.0
}

/// Label, loan, loan year, term, repayments, lodgment day and rates.
type Div7AVector<'a> = (
    &'a str,
    f64,
    i16,
    i16,
    &'a [(Date, f64)],
    Option<Date>,
    &'a [(i16, f64)],
);

/// The call with the optional arguments the vector uses, a date as its Excel serial.
fn div7a_formula(&(_, loan, year, term, pays, lodgment, rates): &Div7AVector) -> String {
    let day = |d: Date| serial(d.year(), d.month(), d.day()).to_string();
    let constant = |rows: Vec<String>| format!("{{{}}}", rows.join(";"));
    let mut args = vec![r(loan), year.to_string(), term.to_string()];
    if !pays.is_empty() || lodgment.is_some() || !rates.is_empty() {
        args.push(if pays.is_empty() {
            String::new()
        } else {
            constant(
                pays.iter()
                    .map(|&(d, a)| format!("{},{}", day(d), r(a)))
                    .collect(),
            )
        });
    }
    if lodgment.is_some() || !rates.is_empty() {
        args.push(lodgment.map_or_else(String::new, day));
    }
    if !rates.is_empty() {
        args.push(constant(
            rates
                .iter()
                .map(|&(y, rate)| format!("{y},{}", r(rate)))
                .collect(),
        ));
    }
    format!("oz.Div7AScheduleλ({})", args.join(","))
}

fn div7a_schedule_cases() -> Vec<Case> {
    let ato = [(date(2014, 8, 31), 20_000.0), (date(2015, 5, 30), 8_000.0)];
    let (lodged, ato_rates) = (Some(date(2015, 5, 15)), [(2015, 0.0595), (2016, 0.0545)]);
    let leap = [(date(2024, 3, 1), 20_000.0)];
    let short = [(date(2024, 6, 30), 5_000.0)];
    let early = [(date(2026, 1, 31), 53_000.0)];
    let last = [(date(2026, 6, 30), 33_000.0), (date(2027, 6, 30), 40_000.0)];
    let secured = [(date(2022, 6, 30), 30_000.0), (date(2023, 6, 30), 30_000.0)];
    let paid_out = |amount| [(date(2026, 6, 30), 33_000.0), (date(2026, 12, 31), amount)];
    let (payout, cent) = (paid_out(33_422.11), paid_out(33_422.10));
    let mid = [(date(2026, 1, 31), 52_453.67)];
    let several = [
        (date(2023, 7, 1), 1_000.0),
        (date(2023, 12, 1), 5_000.0),
        (date(2023, 12, 1), 2_500.0),
        (date(2024, 2, 29), 10_000.0),
        (date(2024, 6, 30), 3_000.0),
    ];
    let below = [(date(2026, 12, 31), 1_000.0)];
    let half = [(date(2026, 8, 1), 1_000.0)];
    let fraction = paid_out(33_422.106);
    let large = [(date(2025, 12, 18), 10_000_000.0)];
    let gone = [(date(2014, 8, 31), 75_000.0)];
    let vectors: [Div7AVector; 17] = [
        // The ATO's worked example: a repayment before the lodgment day, rates given.
        ("ato", 75_000.0, 2014, 7, &ato, lodged, &ato_rates),
        // 2023-24 holds 29 February: 244 days at 100,000 and 122 at 80,000, over 366.
        ("leap", 100_000.0, 2023, 7, &leap, None, &[]),
        // Less paid than the interest: no principal, the loan unchanged.
        ("shortfall", 100_000.0, 2023, 7, &short, None, &[]),
        // 53,000 against 50,000 and 2,453.67 of interest: principal is the 50,000 repaid.
        ("early", 50_000.0, 2025, 7, &early, None, &[]),
        // The term's final year, remaining term 1, more paid than is owing.
        ("final", 60_000.0, 2025, 2, &last, None, &[]),
        // A 25-year secured loan stops after 2027, the last year with a rate.
        ("secured", 400_000.0, 2021, 25, &secured, None, &[]),
        // Paid out mid-way through the final year: below the minimum, yet no shortfall.
        ("payout", 60_000.0, 2025, 2, &payout, None, &[]),
        // A cent less leaves a cent: not repaid, so the shortfall stands.
        ("payout_cent", 60_000.0, 2025, 2, &cent, None, &[]),
        // Paid out to the cent in the first year of 7: no row after it.
        ("payout_mid", 50_000.0, 2025, 7, &mid, None, &[]),
        // 5 repayments in 2023-24, a leap year: 1 July, 2 on 1 December, 29 February, 30 June.
        ("several", 100_000.0, 2023, 7, &several, None, &[]),
        // 8.77% of 1,050 is 92.085: half up gives 92.09, half even or truncation 92.08.
        ("tie", 1_050.0, 2026, 7, &[], None, &[]),
        // 183/365 x 8.77% x 23,139 is 1,017.424999726: 1,017.42, not a half cent.
        ("below_half", 23_139.0, 2026, 7, &below, None, &[]),
        // 31/365 x 8.77% x 18,250 is exactly 135.935: half up gives 135.94. The ATO
        // calculator cuts 31/365 to 20 places first and shows 135.93, a cent less.
        ("exact_half", 18_250.0, 2026, 7, &half, None, &[]),
        // A repayment to a tenth of a cent leaves 0.004, which closes at 0.00.
        ("fraction", 60_000.0, 2025, 2, &fraction, None, &[]),
        // A final-year minimum of exactly 10,050 x 1.0837 = 10,891.185: half up gives
        // 10,891.19. The calculator cuts 1/1.0837 to 20 places first and shows 10,891.18.
        ("final_half", 10_050.0, 2025, 1, &[], None, &[]),
        // 170/365 x 8.37% x 79,221,425 is exactly 3,088,333.305: 3,088,333.31 above $1m.
        ("large", 79_221_425.0, 2025, 7, &large, None, &[]),
        // Repaid before the lodgment day: no amalgamated loan to schedule.
        ("gone", 75_000.0, 2014, 7, &gone, lodged, &ato_rates),
    ];
    vectors.iter().map(div7a_case).collect()
}

/// One vector's case: a schedule drops its header row; a message is returned whole.
fn div7a_case(v @ &(label, loan, year, term, pays, lodgment, rates): &Div7AVector) -> Case {
    let call = div7a_formula(v);
    let (formula, expected) = match div7a_schedule(loan, year, term, pays, lodgment, rates) {
        Ok(rows) => (format!("=DROP({call},1)"), rows),
        Err(message) => (format!("={call}"), one(text(message))),
    };
    case(format!("div7a_schedule_{label}"), formula, expected)
}

fn ato_cases() -> Vec<Case> {
    [ato_turnover_cases(), ato_ratio_cases(), ato_labour_cases()].concat()
}

fn ato_turnover_cases() -> Vec<Case> {
    let turnover = |other: Option<i64>, total| one(int(ato_turnover(other, total)));
    vec![
        case(
            "ato_turnover_keeps_other_sales",
            "=oz.ATOTurnoverλ(480000,500000)",
            turnover(Some(480_000), 500_000),
        ),
        case(
            "ato_turnover_below_half",
            "=oz.ATOTurnoverλ(200000,500000)",
            turnover(Some(200_000), 500_000),
        ),
        case(
            "ato_turnover_exactly_half",
            "=oz.ATOTurnoverλ(250000,500000)",
            turnover(Some(250_000), 500_000),
        ),
        case(
            "ato_turnover_nil",
            r#"=oz.ATOTurnoverλ("",500000)"#,
            turnover(None, 500_000),
        ),
        case(
            "ato_turnover_text",
            r#"=oz.ATOTurnoverλ("x",500000)"#,
            one(text(VALUE)),
        ),
        case(
            "ato_turnover_rows",
            "=oz.ATOTurnoverλ({480000,200000},{500000,500000})",
            row([
                int(ato_turnover(Some(480_000), 500_000)),
                int(ato_turnover(Some(200_000), 500_000)),
            ]),
        ),
    ]
}

fn ato_ratio_cases() -> Vec<Case> {
    let ratio = |amount: i64, turnover: i64| one(float(amount as f64 / turnover as f64));
    vec![
        case(
            "ato_rent_ratio",
            "=oz.ATOBenchmarkRatioλ(24000,480000)",
            ratio(24000, 480_000),
        ),
        case(
            "ato_ratio_zero_turnover",
            "=oz.ATOBenchmarkRatioλ(24000,0)",
            one(text(DIV0)),
        ),
        case(
            "ato_total_expenses",
            "=oz.ATOTotalExpensesRatioλ(410000,480000,30000)",
            ratio(380_000, 480_000),
        ),
        case(
            "ato_total_expenses_no_associates",
            "=oz.ATOTotalExpensesRatioλ(410000,480000)",
            ratio(410_000, 480_000),
        ),
        case(
            "ato_cost_of_sales_wages_in",
            "=oz.ATOCostOfSalesRatioλ(260000,480000,60000)",
            ratio(200_000, 480_000),
        ),
        case(
            "ato_cost_of_sales_wages_out",
            "=oz.ATOCostOfSalesRatioλ(260000,480000)",
            ratio(260_000, 480_000),
        ),
    ]
}

fn ato_labour_cases() -> Vec<Case> {
    vec![
        case(
            "ato_labour_w1_higher",
            "=oz.ATOLabourRatioλ(90000,20000,480000,10000,95000)",
            one(float(ato_labour(90_000, 20_000, 480_000, 10_000, 95_000))),
        ),
        case(
            "ato_labour_w1_lower",
            "=oz.ATOLabourRatioλ(90000,20000,480000,10000,85000)",
            one(float(ato_labour(90_000, 20_000, 480_000, 10_000, 85_000))),
        ),
        case(
            "ato_labour_minimal",
            "=oz.ATOLabourRatioλ(90000,20000,480000)",
            one(float(ato_labour(90_000, 20_000, 480_000, 0, 0))),
        ),
    ]
}

/// ITAA 1997 s 40-285 and s 40-290(2) in the Act's own order: the difference,
/// less the difference times sum of reductions over total decline.
fn balancing_adjustment(termination: f64, adjustable: f64, reductions: f64, decline: f64) -> f64 {
    let amount = termination - adjustable;
    if reductions == 0.0 {
        amount
    } else {
        amount - amount * reductions / decline
    }
}

/// The self-test's cases: the ATO guide's Bridget and Andrew examples and the edges.
fn balancing_adjustment_cases() -> Vec<Case> {
    let ba = |t, a, r, d| float(balancing_adjustment(t, a, r, d));
    vec![
        case(
            "balancing_adjustment_assessable",
            "=oz.BalancingAdjustmentλ(1300,1200)",
            one(ba(1300.0, 1200.0, 0.0, 0.0)),
        ),
        case(
            "balancing_adjustment_deductible",
            "=oz.BalancingAdjustmentλ(1000,1200)",
            one(ba(1000.0, 1200.0, 0.0, 0.0)),
        ),
        case(
            "balancing_adjustment_private_use",
            "=oz.BalancingAdjustmentλ(600,700,120,300)",
            one(ba(600.0, 700.0, 120.0, 300.0)),
        ),
        case(
            "balancing_adjustment_a_third_off",
            "=oz.BalancingAdjustmentλ(9000,6000,1000,3000)",
            one(ba(9000.0, 6000.0, 1000.0, 3000.0)),
        ),
        case(
            "balancing_adjustment_unrounded",
            "=oz.BalancingAdjustmentλ(1000,0,1,3)",
            one(ba(1000.0, 0.0, 1.0, 3.0)),
        ),
        case(
            "balancing_adjustment_wholly_private",
            "=oz.BalancingAdjustmentλ(5000,2000,800,800)",
            one(ba(5000.0, 2000.0, 800.0, 800.0)),
        ),
        case(
            "balancing_adjustment_column",
            "=oz.BalancingAdjustmentλ({1300;1000;600},{1200;1200;700},{0;0;120},{0;0;300})",
            column([
                ba(1300.0, 1200.0, 0.0, 0.0),
                ba(1000.0, 1200.0, 0.0, 0.0),
                ba(600.0, 700.0, 120.0, 300.0),
            ]),
        ),
        case(
            "balancing_adjustment_error_decline",
            "=oz.BalancingAdjustmentλ(100,50,0,NA())",
            one(text(NA)),
        ),
    ]
}

/// ITAA 1997 s 296-40 and s 296-45: the share of the balance above a threshold, as a
/// percentage rounded to 2 places (up from 5 in the third), and nil at or below it.
fn division_296_percentage(balance: f64, threshold: f64) -> f64 {
    if balance <= threshold {
        return 0.0;
    }
    ((balance - threshold) / balance * 10_000.0).round() / 100.0
}

/// 2026-27 Division 296 tax: Imposition Act s 5 charges 15% of taxable superannuation
/// earnings ($3m threshold) and 10% of the very large component ($10m), each the
/// earnings times its percentage, and nothing when the earnings are not above nil.
fn division_296(earnings: f64, balance: f64) -> f64 {
    if earnings <= 0.0 {
        return 0.0;
    }
    let large = earnings * division_296_percentage(balance, 3_000_000.0) / 100.0;
    let very_large = earnings * division_296_percentage(balance, 10_000_000.0) / 100.0;
    0.15 * large + 0.10 * very_large
}

fn division_296_cases() -> Vec<Case> {
    let tax = |earnings, balance| float(division_296(earnings, balance));
    let mut cases: Vec<Case> = [
        ("large_balance", 200_000.0, 4_000_000.0),
        ("very_large_balance", 500_000.0, 12_500_000.0),
        ("rounded_percentage", 70_000.0, 3_500_000.0),
        ("exact_tie", 100_000.0, 3_840_000.0),
        ("at_ten_million", 100_000.0, 10_000_000.0),
        ("below_threshold", 100_000.0, 2_900_000.0),
        ("negative_earnings", -50_000.0, 5_000_000.0),
        ("unrounded", 1.0, 3_500_000.0),
    ]
    .into_iter()
    .map(|(id, earnings, balance)| {
        case(
            format!("division_296_{id}"),
            format!("=oz.Division296Taxλ({earnings},{balance},2027)"),
            one(tax(earnings, balance)),
        )
    })
    .collect();
    cases.push(case(
        "division_296_column",
        "=oz.Division296Taxλ({200000;500000;70000;100000},{4000000;12500000;3500000;2900000},2027)",
        column([
            tax(200_000.0, 4_000_000.0),
            tax(500_000.0, 12_500_000.0),
            tax(70_000.0, 3_500_000.0),
            tax(100_000.0, 2_900_000.0),
        ]),
    ));
    cases
}

/// The ATO's resident tax tables ('Tax rates - Australian residents'), each from the year
/// its income year ends: each row's threshold, the tax at it in dollars and the rate above
/// it in tenths of a cent a dollar; then the Temporary Budget Repair Levy above $180,000.
type ResidentTable = (i64, [(i64, i64, i64); 4], i64);

const RESIDENT_TABLES: [ResidentTable; 8] = {
    const OLD: [(i64, i64, i64); 4] = [
        (18_200, 0, 190),
        (37_000, 3_572, 325),
        (80_000, 17_547, 370),
        (180_000, 54_547, 450),
    ];
    const MID: [(i64, i64, i64); 4] = [
        (18_200, 0, 190),
        (37_000, 3_572, 325),
        (87_000, 19_822, 370),
        (180_000, 54_232, 450),
    ];
    [
        (2013, OLD, 0),
        (2015, OLD, 20),
        (2017, MID, 20),
        (2018, MID, 0),
        (
            2019,
            [
                (18_200, 0, 190),
                (37_000, 3_572, 325),
                (90_000, 20_797, 370),
                (180_000, 54_097, 450),
            ],
            0,
        ),
        (
            2021,
            [
                (18_200, 0, 190),
                (45_000, 5_092, 325),
                (120_000, 29_467, 370),
                (180_000, 51_667, 450),
            ],
            0,
        ),
        (
            2025,
            [
                (18_200, 0, 160),
                (45_000, 4_288, 300),
                (135_000, 31_288, 370),
                (190_000, 51_638, 450),
            ],
            0,
        ),
        (
            2027,
            [
                (18_200, 0, 150),
                (45_000, 4_020, 300),
                (135_000, 31_020, 370),
                (190_000, 51_370, 450),
            ],
            0,
        ),
    ]
};

/// Resident tax in tenths of a cent on whole-dollar `income` for the income year ending in
/// `year`, as the ATO's table reads: the tax at the highest threshold passed plus the rate on
/// the excess, and the repair levy.
fn resident_tax(income: i64, year: i64) -> i64 {
    let (_, rows, levy) = RESIDENT_TABLES
        .iter()
        .rev()
        .find(|table| table.0 <= year)
        .expect("a table");
    let tax = rows
        .iter()
        .rev()
        .find(|row| income > row.0)
        .map_or(0, |&(threshold, base, rate)| {
            base * 1000 + (income - threshold) * rate
        });
    tax + (income - 180_000).max(0) * levy
}

/// ITAA 1936 s 159ZRD(2) and (3): a recent accrual year's rate in thousandths, its extra
/// tax (tenths of a cent) over its arrears cut to 3 places, plus 0.001 when the fourth is over 4.
fn arrears_rate(extra: i64, arrears: i64) -> i64 {
    let ten_thousandths = extra * 10 / arrears;
    ten_thousandths / 10 + i64::from(ten_thousandths % 10 > 4)
}

/// The lump sum payment in arrears tax offset, ITAA 1936 ss 159ZRA to 159ZRD, in dollars.
/// Each accrual year is (year, arrears, taxable income), its taxable income also its normal
/// taxable income.
fn lump_sum_arrears(taxable: i64, normal: i64, receipt: i64, years: &[(i64, i64, i64)]) -> f64 {
    let total: i64 = years.iter().map(|year| year.1).sum();
    if total == 0 || total * 10 < (normal - total).max(0) {
        return 0.0;
    }
    let extra = |income: i64, arrears: i64, year: i64| {
        resident_tax(income + arrears, year) - resident_tax(income, year)
    };
    let mut sorted = years.to_vec();
    sorted.sort_by_key(|year| std::cmp::Reverse(year.0));
    let (recent, distant) = sorted.split_at(sorted.len().min(2));
    let mut notional = recent.iter().map(|&(y, a, i)| extra(i, a, y)).sum::<i64>() as f64;
    if !distant.is_empty() {
        let rates: i64 = recent
            .iter()
            .map(|&(y, a, i)| arrears_rate(extra(i, a, y), a))
            .sum();
        let owed: i64 = distant.iter().map(|year| year.1).sum();
        notional += (owed * rates) as f64 / 2.0;
    }
    let on_arrears = extra(taxable - total, total, receipt) as f64;
    (on_arrears - notional).max(0.0) / 1000.0
}

/// The ATO's 2 examples on its 'Lump sum payment in arrears' page, then made-up figures.
/// Anthony's case is our own worked case on the ATO's facts: the ATO gives his 2016-17 rate
/// (37%) but not his 2016-17 taxable income, so $100,000 is assumed; any figure from $87,001
/// to $136,021 keeps all $43,979 in the 2016-17 37% band. Sudeep's accrual year and its
/// income are assumed too; they cannot change his nil, as he fails the 10% test.
fn lump_sum_arrears_cases() -> Vec<Case> {
    [
        lump_sum_arrears_example_cases(),
        lump_sum_arrears_year_cases(),
    ]
    .concat()
}

fn arrears_offset(taxable: i64, normal: i64, receipt: i64, years: &[(i64, i64, i64)]) -> Json {
    one(float(lump_sum_arrears(taxable, normal, receipt, years)))
}

fn lump_sum_arrears_example_cases() -> Vec<Case> {
    let f = "=oz.LumpSumArrearsOffsetλ";
    vec![
        case(
            "lump_sum_arrears_anthony_own_2017_income",
            format!("{f}(314166,2026,2017,43979,100000,202935)"),
            arrears_offset(314_166, 202_935, 2026, &[(2017, 43_979, 100_000)]),
        ),
        case(
            "lump_sum_arrears_ato_sudeep",
            format!("{f}(53000,2026,2025,3500,50000)"),
            arrears_offset(53_000, 53_000, 2026, &[(2025, 3_500, 50_000)]),
        ),
        case(
            "lump_sum_arrears_notional_higher",
            format!("{f}(34000,2026,{{2023;2024}},{{4000;4500}},{{25000;25500}})"),
            arrears_offset(
                34_000,
                34_000,
                2026,
                &[(2023, 4_000, 25_000), (2024, 4_500, 25_500)],
            ),
        ),
        case(
            "lump_sum_arrears_ten_percent_met",
            format!("{f}(55000,2026,2024,5000,40000)"),
            arrears_offset(55_000, 55_000, 2026, &[(2024, 5_000, 40_000)]),
        ),
        case(
            "lump_sum_arrears_ten_percent_missed",
            format!("{f}(55001,2026,2024,5000,40000)"),
            arrears_offset(55_001, 55_001, 2026, &[(2024, 5_000, 40_000)]),
        ),
    ]
}

fn lump_sum_arrears_year_cases() -> Vec<Case> {
    let years = [
        (2024, 3_000, 48_000),
        (2023, 2_500, 43_900),
        (2022, 1_400, 0),
        (2021, 1_700, 0),
        (2020, 1_400, 0),
        (2019, 1_000, 0),
    ];
    let mut not_raised = years;
    not_raised[1].2 = 43_898;
    let f = "=oz.LumpSumArrearsOffsetλ";
    let blanks = "\"\";\"\";\"\";\"\"";
    vec![
        case(
            "lump_sum_arrears_two_recent_years",
            format!("{f}(60000,2026,{{2024;2023}},{{3000;2500}},{{48000;43900}})"),
            arrears_offset(60_000, 60_000, 2026, &years[..2]),
        ),
        case(
            "lump_sum_arrears_distant_years",
            format!(
                "{f}(60000,2026,{{2024;2023;2022;2021;2020;2019}},{{3000;2500;1400;1700;1400;1000}},{{48000;43900;{blanks}}})"
            ),
            arrears_offset(60_000, 60_000, 2026, &years),
        ),
        case(
            "lump_sum_arrears_any_order",
            format!(
                "{f}(60000,2026,{{2020;2023;2019;2024;2022;2021}},{{1400;2500;1000;3000;1400;1700}},{{\"\";43900;\"\";48000;\"\";\"\"}})"
            ),
            arrears_offset(60_000, 60_000, 2026, &years),
        ),
        case(
            "lump_sum_arrears_rate_not_raised",
            format!(
                "{f}(60000,2026,{{2024;2023;2022;2021;2020;2019}},{{3000;2500;1400;1700;1400;1000}},{{48000;43898;{blanks}}})"
            ),
            arrears_offset(60_000, 60_000, 2026, &not_raised),
        ),
        case(
            "lump_sum_arrears_repair_levy",
            format!("{f}(400000,2017,2014,50000,200000)"),
            arrears_offset(400_000, 400_000, 2017, &[(2014, 50_000, 200_000)]),
        ),
        case(
            "lump_sum_arrears_nil_arrears",
            format!("{f}(50000,2026,2024,0,40000)"),
            arrears_offset(50_000, 50_000, 2026, &[(2024, 0, 40_000)]),
        ),
    ]
}

fn rate_cases() -> Vec<Case> {
    [rate_lookup_cases(), rate_refusal_cases()].concat()
}

fn rate_lookup_cases() -> Vec<Case> {
    let table = "DATE(2026,{1;7;10},1),{0.04;0.045;0.05}";
    let starts = [serial(2026, 1, 1), serial(2026, 7, 1), serial(2026, 10, 1)];
    let rates = [0.04, 0.045, 0.05];
    let rate = |date: i64| rate_at_date(&starts, &rates, date).map_or(Json::Null, float);
    vec![
        case(
            "rate_at_date_example",
            format!("=oz.RateAtDateλ({table},DATE(2026,8,15))"),
            one(rate(serial(2026, 8, 15))),
        ),
        case(
            "rate_at_date_on_start",
            format!("=oz.RateAtDateλ({table},DATE(2026,10,1))"),
            one(rate(serial(2026, 10, 1))),
        ),
        case(
            "rate_at_date_before_first",
            format!("=oz.RateAtDateλ({table},DATE(2025,12,31))"),
            one(text(NA)),
        ),
        case(
            "rate_at_date_column",
            format!("=oz.RateAtDateλ({table},DATE(2026,{{3;7;12}},1))"),
            column([3, 7, 12].map(|month| rate(serial(2026, month, 1)))),
        ),
        case(
            "rate_at_date_text_date",
            format!(r#"=oz.RateAtDateλ({table},"2026-08-01")"#),
            one(text(VALUE)),
        ),
    ]
}

fn rate_refusal_cases() -> Vec<Case> {
    vec![
        case(
            "rate_at_date_unsorted",
            "=oz.RateAtDateλ(DATE(2026,{7;1},1),{0.04;0.045},DATE(2026,8,1))",
            one(text(
                "RateAtDateλ needs EffectiveDates in ascending order. Sort the table by effective date.",
            )),
        ),
        case(
            "rate_at_date_repeated",
            "=oz.RateAtDateλ(DATE(2026,{7;7},1),{0.04;0.045},DATE(2026,8,1))",
            one(text(
                "RateAtDateλ found an effective date that repeats. Keep one rate for each date.",
            )),
        ),
        case(
            "rate_at_date_gap",
            r#"=oz.RateAtDateλ(DATE(2026,{1;7},1),{0.04;""},DATE(2026,8,1))"#,
            one(text(
                "RateAtDateλ needs EffectiveDates and Rates of the same length with a number in every \
                 entry. A blank or text entry leaves a gap in the table.",
            )),
        ),
    ]
}

/// Month of the financial year that starts in month `start`, from 1 to 12.
fn fy_month(day: Date, start: i64) -> i64 {
    (i64::from(day.month()) - start).rem_euclid(12) + 1
}

/// Each row's total over the dates from the first day of as_at's financial year.
fn year_to_date(rows: &[[i64; 4]; 2], dates: &[Date; 4], as_at: Date, start: i8) -> Json {
    let first = date(as_at.year() - i16::from(as_at.month() < start), start, 1);
    column(rows.iter().map(|row| {
        let in_year = row
            .iter()
            .zip(dates)
            .filter(|(_, day)| first <= **day && **day <= as_at);
        int(in_year.map(|(value, _)| value).sum())
    }))
}

/// Actual less budget, signed by the line's type: 1 for income, -1 for an expense.
fn variance(actual: i64, budget: i64, kind: i64) -> i64 {
    (actual - budget) * kind
}

/// The signed variance as a fraction of the budget's size.
fn variance_pct(actual: i64, budget: i64, kind: i64) -> Json {
    float(variance(actual, budget, kind) as f64 / budget.abs() as f64)
}

fn variance_cases() -> Vec<Case> {
    vec![
        case(
            "variance_income_above",
            "=oz.Varianceλ(120,100)",
            one(int(variance(120, 100, 1))),
        ),
        case(
            "variance_expense_below",
            "=oz.Varianceλ(90,100,-1)",
            one(int(variance(90, 100, -1))),
        ),
        case(
            "variance_types_by_line",
            "=oz.Varianceλ({120;90;80},{100;100;100},{1;-1;1})",
            column(
                [(120, 100, 1), (90, 100, -1), (80, 100, 1)]
                    .map(|(a, b, t)| int(variance(a, b, t))),
            ),
        ),
        case(
            "variance_type_refused",
            "=oz.Varianceλ(120,100,2)",
            one(text(
                "Varianceλ needs Type to be 1 for income or -1 for an expense in every entry.",
            )),
        ),
        case(
            "variance_pct_income",
            "=oz.VariancePctλ(110,100)",
            one(variance_pct(110, 100, 1)),
        ),
        case(
            "variance_pct_negative_budget",
            "=oz.VariancePctλ(-30,-20)",
            one(variance_pct(-30, -20, 1)),
        ),
        case(
            "variance_pct_negative_budget_expense",
            "=oz.VariancePctλ(-30,-20,-1)",
            one(variance_pct(-30, -20, -1)),
        ),
        case(
            "variance_pct_zero_budget",
            "=oz.VariancePctλ(5,0)",
            one(text(DIV0)),
        ),
    ]
}

fn year_to_date_cases() -> Vec<Case> {
    let rows = [[10, 20, 30, 40], [1, 2, 3, 4]];
    let months = [5, 6, 7, 8].map(|month| date(2026, month, 1));
    let dates = "DATE(2026,{5,6,7,8},1)";
    let grid = "{10,20,30,40;1,2,3,4}";
    vec![
        case(
            "year_to_date_example",
            format!("=oz.YearToDateλ({grid},{dates},DATE(2026,8,31))"),
            year_to_date(&rows, &months, date(2026, 8, 31), 7),
        ),
        case(
            "year_to_date_june",
            format!("=oz.YearToDateλ({grid},{dates},DATE(2026,6,30))"),
            year_to_date(&rows, &months, date(2026, 6, 30), 7),
        ),
        case(
            "year_to_date_calendar",
            format!("=oz.YearToDateλ({grid},{dates},DATE(2026,7,15),1)"),
            year_to_date(&rows, &months, date(2026, 7, 15), 1),
        ),
        case(
            "year_to_date_shape",
            format!("=oz.YearToDateλ({grid},DATE(2026,{{5,6,7}},1),DATE(2026,8,31))"),
            one(text(
                "YearToDateλ needs Dates to be one row with a date for each column of Values.",
            )),
        ),
    ]
}

fn financial_period_cases() -> Vec<Case> {
    let quarter = |month| (fy_month(date(2026, month, 1), 7) - 1) / 3 + 1;
    vec![
        case(
            "financial_month_row",
            "=oz.FinancialMonthλ(DATE(2026,{1,6,7,12},15))",
            row([1, 6, 7, 12].map(|month| int(fy_month(date(2026, month, 15), 7)))),
        ),
        case(
            "financial_month_april_start",
            "=oz.FinancialMonthλ(DATE(2026,{3;4},1),4)",
            column([3, 4].map(|month| int(fy_month(date(2026, month, 1), 4)))),
        ),
        case(
            "financial_quarter_row",
            "=oz.FinancialQuarterλ(DATE(2026,{7,9,10,1,6},1))",
            row([7, 9, 10, 1, 6].map(|month| int(quarter(month)))),
        ),
        case(
            "financial_quarter_start_refused",
            "=oz.FinancialQuarterλ(DATE(2026,7,1),13)",
            one(text(
                "FinancialQuarterλ needs StartMonth to be one whole number from 1 to 12.",
            )),
        ),
    ]
}

fn refusal_cases() -> Vec<Case> {
    let per_row = [([120, 130], 1), ([90, 80], -1)]
        .map(|(row, t)| Json::Array(row.map(|a| int(variance(a, 100, t))).into()));
    vec![
        case(
            "variance_type_row_refused",
            "=oz.Varianceλ({120;90},{100;100},{1,-1})",
            one(text(
                "Varianceλ needs Actual and Budget of the same shape, and Type as one value, one for each row or one for each cell.",
            )),
        ),
        case(
            "variance_type_per_row_across_months",
            "=oz.Varianceλ({120,130;90,80},{100,100;100,100},{1;-1})",
            Json::Array(per_row.into()),
        ),
        case(
            "variance_text_amount_refused",
            r#"=oz.Varianceλ("120",100)"#,
            one(text(
                "Varianceλ needs Actual and Budget to hold numbers or blank cells; text and TRUE or FALSE are refused.",
            )),
        ),
        case(
            "year_to_date_start_range_refused",
            "=oz.YearToDateλ({10,20},DATE(2026,{2,5},1),DATE(2026,8,31),{1,7})",
            one(text(
                "YearToDateλ needs StartMonth to be one whole number from 1 to 12.",
            )),
        ),
        case(
            "year_to_date_boolean_refused",
            "=oz.YearToDateλ({TRUE,20},DATE(2026,{7,8},1),DATE(2026,8,31))",
            one(text(
                "YearToDateλ needs Values to hold numbers or blank cells; text and TRUE or FALSE are refused.",
            )),
        ),
    ]
}

/// Every case, in the order the committed file lists them.
/// The income test measures (ITAA 1997 s 995-1 and s 293-20(1)(a), ITAA 1936 s 6(1), HESA
/// s 154-5, Family Assistance Act Sch 3 cl 2 and 4, Co-contribution Act s 8) from the 16
/// components in `oz.IncomeTestλ`'s order. Section 57A fringe benefits count at 53% (1 less the
/// 47% FBT rate, FBTAA s 135Q(4)) in the adjusted fringe benefits total.
fn income_test(measure: &str, c: [f64; 16]) -> f64 {
    let taxable = (c[0] - c[1]).max(0.0);
    let reported = c[3] + c[4];
    let adjusted = c[3] * 0.53 + c[4];
    let losses = c[8] + c[9];
    let contributions = (c[5] + c[6] - c[7]).max(0.0);
    let surcharge = taxable + c[2] + reported + contributions + losses;
    match measure {
        "surcharge" => surcharge,
        "division293" => surcharge - contributions,
        "rebate" => taxable + contributions + losses + adjusted,
        "repayment" => taxable + losses + reported + c[12] + contributions,
        "adjusted" => taxable + adjusted + c[11] + losses + c[10] + contributions - c[13],
        "cocontribution" => c[14] - c[1] + reported + (c[5] - c[7]).max(0.0) - c[15],
        "spouse" => c[14] - c[1] + reported + (c[5] - c[7]).max(0.0),
        _ => panic!("unknown measure {measure}"),
    }
}

const INCOME_ALL: [f64; 16] = [
    120_000.0, 10_000.0, 3_000.0, 5_000.0, 2_000.0, 8_000.0, 4_000.0, 1_000.0, 1_500.0, 2_500.0,
    600.0, 900.0, 400.0, 700.0, 150_000.0, 6_000.0,
];
const INCOME_ONLY: [f64; 16] = [
    60_000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 65_000.0, 0.0,
];
/// Taxable income 5,000 below an FHSS amount of 8,000; employer contributions 2,000 below excess
/// concessional contributions of 3,000; assessable income 9,000.
const INCOME_FLOOR: [f64; 16] = [
    5_000.0, 8_000.0, 0.0, 0.0, 0.0, 2_000.0, 0.0, 3_000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 9_000.0,
    0.0,
];
/// Section 57A fringe benefits of 10,000 reported, and nothing else.
const INCOME_57A: [f64; 16] = [
    0.0, 0.0, 0.0, 10_000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
];
const INCOME_MEASURES: [&str; 7] = [
    "surcharge",
    "division293",
    "rebate",
    "repayment",
    "adjusted",
    "cocontribution",
    "spouse",
];
/// Hand-worked expected values: one row for each of `INCOME_ALL`, `INCOME_ONLY`, `INCOME_FLOOR`
/// and `INCOME_57A`, one column for each of `INCOME_MEASURES`.
///
/// Every component: taxable income less FHSS 110,000; reportable fringe benefits 7,000 and
/// adjusted 4,650 (5,000 x 0.53 + 2,000); losses 4,000; contributions 8,000 + 4,000 - 1,000 =
/// 11,000. Surcharge 110,000 + 3,000 + 7,000 + 11,000 + 4,000 = 135,000; Division 293 less the
/// 11,000 = 124,000; rebate 110,000 + 11,000 + 4,000 + 4,650 = 129,650; repayment 110,000 +
/// 4,000 + 7,000 + 400 + 11,000 = 132,400; adjusted 110,000 + 4,650 + 900 + 4,000 + 600 + 11,000
/// less 700 = 130,450; co-contribution 150,000 - 10,000 + 7,000 + (8,000 - 1,000) - 6,000 is
/// 148,000; spouse (ITAA 1997 s 290-230(2)(c) and (5)) the same before business deductions is
/// 154,000.
///
/// Alone, taxable income 60,000 gives 60,000 for the first 5 and assessable income 65,000 gives
/// 65,000 for co-contribution and spouse.
///
/// Floors: taxable income disregarding the FHSS amount is max(0, 5,000 - 8,000) = 0, as taxable
/// income is never below nil (ITAA 1997 s 4-15), and reportable super contributions are the
/// employer 2,000 reduced, but not below zero, by excess concessional 3,000: 0, so the first 5
/// are 0. Co-contribution (Co-contribution Act s 8 and 8(1A)) and spouse (s 290-230(5)) take
/// assessable income less the FHSS amount, 9,000 - 8,000 = 1,000, plus the reduced 0: 1,000.
///
/// Section 57A: FBTAA s 135Q(4) reports the quasi amount x 1 / (1 - 47%), so the amount itself
/// is 10,000 x 0.53 = 5,300. The adjusted fringe benefits total (ITAA 1936 s 6(1); Family
/// Assistance Act Sch 3 cl 4) takes 5,300 in rebate and adjusted; the reportable fringe benefits
/// total takes 10,000 in full in surcharge (s 995-1), Division 293 (surcharge income less nil
/// contributions), repayment (HESA s 154-5), co-contribution (s 8) and spouse (s 290-230(2)(c)).
const INCOME_EXPECTED: [[f64; 7]; 4] = [
    [
        135_000.0, 124_000.0, 129_650.0, 132_400.0, 130_450.0, 148_000.0, 154_000.0,
    ],
    [
        60_000.0, 60_000.0, 60_000.0, 60_000.0, 60_000.0, 65_000.0, 65_000.0,
    ],
    [0.0, 0.0, 0.0, 0.0, 0.0, 1_000.0, 1_000.0],
    [
        10_000.0, 10_000.0, 5_300.0, 10_000.0, 5_300.0, 10_000.0, 10_000.0,
    ],
];

/// Each measure on every component present and on taxable and assessable income alone, then
/// the floors and the section 57A factor: hand-worked in docs/australian-modelling.md.
fn income_test_cases() -> Vec<Case> {
    let column = |c: &[f64; 16]| {
        let cells: Vec<String> = c.iter().map(|x| x.to_string()).collect();
        format!("{{{}}}", cells.join(";"))
    };
    let mut cases = Vec::new();
    for ((name, c), expected) in [
        ("every", INCOME_ALL),
        ("only", INCOME_ONLY),
        ("floor", INCOME_FLOOR),
        ("57a", INCOME_57A),
    ]
    .into_iter()
    .zip(INCOME_EXPECTED)
    {
        for (measure, value) in INCOME_MEASURES.into_iter().zip(expected) {
            cases.push(case(
                format!("income_test_{measure}_{name}"),
                format!("=oz.IncomeTestλ(\"{measure}\",{},2026)", column(&c)),
                one(float(value)),
            ));
        }
    }
    cases
}

/// PCG 2021/4 para 76 Table 1: each factor's band edges in per cent, highest first, and
/// whether a measure on the edge falls below it (`>` in the table) or reaches it (`>=`:
/// factor 1's 50% and factor 2's 30%, PCG 2021/4EC issue 29).
const PCG_EDGES: [[(i64, bool); 5]; 3] = [
    [(90, true), (75, true), (60, true), (50, false), (25, true)],
    [(40, true), (35, true), (30, false), (25, true), (20, true)],
    [
        (200, true),
        (150, true),
        (100, true),
        (90, true),
        (70, true),
    ],
];

/// An amount in whole cents, half away from zero as Excel's ROUND.
fn to_cents(amount: f64) -> i64 {
    (amount * 100.0).round() as i64
}

/// Table 1's score for `amount` over `base`, both in cents: 1 above the first edge and
/// 1 more for each edge not reached, tested on integers.
fn pcg_score(factor: usize, amount: i64, base: i64) -> i64 {
    let below = PCG_EDGES[factor]
        .iter()
        .filter(|&&(edge, strict)| {
            let (part, whole) = (
                100 * i128::from(amount),
                i128::from(edge) * i128::from(base),
            );
            if strict { part <= whole } else { part < whole }
        })
        .count();
    1 + i64::try_from(below).expect("5 edges at most")
}

/// Label, returned, entitlement, tax rows ((a) only, or (a) and (b)), benchmark and
/// remuneration.
type PcgVector = (String, f64, f64, Vec<Vec<f64>>, Option<f64>, Option<f64>);

/// PCG 2021/4's risk assessment as `oz.ProfitAllocationλ` spills it: the 3 factors'
/// amount, base, measure and score, then the aggregate and the zone (para 78 Table 2;
/// para 81 when the IPP returns the whole entitlement).
fn profit_allocation(v: &PcgVector) -> (Vec<[f64; 4]>, i64, &'static str) {
    let (_, returned, entitlement, tax, benchmark, remuneration) = v;
    let (ret, ent) = (to_cents(*returned), to_cents(*entitlement));
    let paid: i64 = tax
        .iter()
        .map(|row| to_cents(row.iter().copied().fold(f64::MIN, f64::max)))
        .sum();
    let whole = ret == ent;
    let s1 = pcg_score(0, ret, ent);
    let s2 = if whole { 0 } else { pcg_score(1, paid, ent) };
    let line = |a: i64, b: i64, score: i64| {
        [
            a as f64 / 100.0,
            b as f64 / 100.0,
            a as f64 / b as f64,
            score as f64,
        ]
    };
    let mut rows = vec![line(ret, ent, s1), line(paid, ent, s2)];
    let s3 = benchmark.map_or(0, |benchmark| {
        let (rem, ben) = (
            to_cents(remuneration.unwrap_or(*returned)),
            to_cents(benchmark),
        );
        let s3 = if whole { 0 } else { pcg_score(2, rem, ben) };
        rows.push(line(rem, ben, s3));
        s3
    });
    let total = s1 + s2 + s3;
    let (green, amber) = if benchmark.is_some() {
        (10, 12)
    } else {
        (7, 8)
    };
    let zone = if whole || total <= green {
        "Green: low risk"
    } else if total <= amber {
        "Amber: moderate risk"
    } else {
        "Red: high risk"
    };
    (rows, total, zone)
}

fn pcg_formula((_, returned, entitlement, tax, benchmark, remuneration): &PcgVector) -> String {
    let rows: Vec<String> = tax
        .iter()
        .map(|row| row.iter().map(f64::to_string).collect::<Vec<_>>().join(","))
        .collect();
    let mut args = format!("{returned},{entitlement},{{{}}}", rows.join(";"));
    if let Some(benchmark) = benchmark {
        args += &format!(",{benchmark}");
    }
    if let Some(remuneration) = remuneration {
        args += &format!(",{remuneration}");
    }
    format!("=oz.ProfitAllocationλ({args})")
}

fn pcg_case(v: &PcgVector) -> Case {
    let (rows, total, zone) = profit_allocation(v);
    let labels = [
        "1 Returned by the IPP (para 82)",
        "2 Total effective tax rate (para 85)",
        "3 Remuneration to benchmark (para 100)",
    ];
    let mut grid = vec![Json::Array(
        ["PCG 2021/4 factor", "Amount", "Base", "Measure", "Score"]
            .map(text)
            .to_vec(),
    )];
    for (label, row) in labels.iter().zip(&rows) {
        let mut cells = vec![text(label)];
        cells.extend(row.iter().map(|&x| float(x)));
        grid.push(Json::Array(cells));
    }
    if rows.len() == 2 {
        grid.push(Json::Array(vec![
            text("3 Not used (para 80)"),
            text(""),
            text(""),
            text(""),
            float(0.0),
        ]));
    }
    grid.push(Json::Array(vec![
        text("Aggregate and zone (para 78), if gateways 1 and 2 are passed"),
        text(""),
        text(""),
        text(zone),
        float(total as f64),
    ]));
    case(
        format!("pcg_2021_4_{}", v.0),
        pcg_formula(v),
        Json::Array(grid),
    )
}

/// The tax rows of a column of amounts, one for each person or entity.
fn pcg_column(amounts: &[f64]) -> Vec<Vec<f64>> {
    amounts.iter().map(|&x| vec![x]).collect()
}

fn pcg_two(label: &str, returned: f64, entitlement: f64, tax: &[f64]) -> PcgVector {
    (
        label.into(),
        returned,
        entitlement,
        pcg_column(tax),
        None,
        None,
    )
}

fn pcg_three(
    label: &str,
    returned: f64,
    entitlement: f64,
    tax: &[f64],
    benchmark: f64,
) -> PcgVector {
    (
        label.into(),
        returned,
        entitlement,
        pcg_column(tax),
        Some(benchmark),
        None,
    )
}

/// PCG 2021/4 case studies 1 to 12.
fn pcg_case_studies() -> Vec<PcgVector> {
    vec![
        pcg_two("case_1", 330_000.0, 600_000.0, &[119_167.0, 70_200.0]),
        pcg_two(
            "case_2",
            480_000.0,
            880_000.0,
            &[186_667.0, 83_200.0, 16_467.0],
        ),
        pcg_two("case_3", 162_500.0, 250_000.0, &[45_192.0, 22_750.0]),
        pcg_two("case_4", 325_000.0, 500_000.0, &[116_916.0, 49_817.0]),
        pcg_two("case_5", 300_000.0, 500_000.0, &[105_666.0, 52_000.0]),
        pcg_two("case_6", 65_000.0, 65_000.0, &[11_592.0]),
        pcg_three(
            "case_7",
            360_000.0,
            600_000.0,
            &[132_667.0, 51_667.0, 15_600.0],
            350_000.0,
        ),
        pcg_two(
            "case_8",
            360_000.0,
            600_000.0,
            &[132_667.0, 51_667.0, 15_600.0],
        ),
        pcg_two("case_9", 300_000.0, 600_000.0, &[105_667.0, 78_000.0]),
        pcg_two(
            "case_10",
            200_000.0,
            400_000.0,
            &[60_667.0, 40_567.0, 13_000.0],
        ),
        pcg_two("case_11", 300_000.0, 400_000.0, &[105_667.0, 26_000.0]),
        pcg_two(
            "case_12",
            300_000.0,
            600_000.0,
            &[105_667.0, 52_000.0, 22_967.0],
        ),
    ]
}

/// Every worked example of PCG 2021/4 (examples 4 to 6, case studies 1 to 12) and of the
/// ATO's page on it (Brooke, Chris, Julie, Ashley), with the inputs as each gives them.
fn pcg_examples() -> Vec<PcgVector> {
    // Example 4, paras 87 to 93: each person's (a) and (b).
    let pairs = [
        [240_667.0, 240_667.0],
        [22_967.0, 22_967.0],
        [22_967.0, 33_850.0],
        [22_967.0, 6_717.0],
        [22_967.0, 0.0],
        [22_967.0, 22_967.0],
    ];
    let four = pairs.iter().map(|p| p.to_vec()).collect();
    // Example 5, para 94: (a) on $560,000 of firm income, (b) $245,167 less $6,717.
    let five = vec![vec![222_667.0, 238_450.0]];
    let mut v = vec![
        ("example_4".into(), 600_000.0, 1_100_000.0, four, None, None),
        ("example_5".into(), 600_000.0, 600_000.0, five, None, None),
        // Example 6, paras 98 and 99. IPP 2's Returned is the salary (para 82); the
        // example states only the effective tax rate.
        pcg_two("example_6_ipp_1", 200_000.0, 200_000.0, &[60_667.0]),
        pcg_two(
            "example_6_ipp_2",
            75_000.0,
            231_015.0,
            &[14_842.0, 73_327.05],
        ),
    ];
    v.extend(pcg_case_studies());
    v.extend([
        pcg_two(
            "brooke",
            297_500.0,
            425_000.0,
            &[104_542.0, 6_717.0, 20_150.0],
        ),
        // Chris's own tax is not given: 2020-21 resident rates on $500,000 ($195,667, the
        // PCG's basis), and the firm's $150,000 on his share of retained profits.
        pcg_two("chris", 500_000.0, 1_000_000.0, &[195_667.0, 150_000.0]),
        pcg_three(
            "julie",
            380_000.0,
            800_000.0,
            &[141_667.0, 96_200.0, 6_717.0],
            325_000.0,
        ),
        pcg_three(
            "ashley",
            147_000.0,
            700_000.0,
            &[39_457.0, 33_167.0, 109_980.0],
            250_000.0,
        ),
    ]);
    v
}

/// The examples, then: a tax total that is 30% only in whole cents; a separate
/// remuneration; a benchmark with the whole entitlement returned; and each band edge of
/// Table 1 a cent below, on and a cent above it, on a base of $1,000,000.
fn pcg_vectors() -> Vec<PcgVector> {
    let col = pcg_column;
    let mut v = pcg_examples();
    v.push((
        "binary_edge".into(),
        500_000.0,
        1e6,
        col(&[100_000.1, 199_999.9]),
        None,
        None,
    ));
    let paid = col(&[183_667.0]);
    v.push((
        "remuneration".into(),
        300_000.0,
        600_000.0,
        paid,
        Some(2e5),
        Some(420_000.0),
    ));
    v.push((
        "whole_with_benchmark".into(),
        65_000.0,
        65_000.0,
        col(&[11_592.0]),
        Some(5e5),
        None,
    ));
    for (factor, edges) in PCG_EDGES.iter().enumerate() {
        for &(edge, _) in edges {
            for (tag, step) in [("below", -0.01), ("at", 0.0), ("above", 0.01)] {
                let label = format!("f{}_{tag}_{edge}", factor + 1);
                let part = edge as f64 * 10_000.0 + step;
                v.push(match factor {
                    0 => (label, part, 1e6, col(&[300_000.0]), None, None),
                    1 => (label, 500_000.0, 1e6, col(&[part]), None, None),
                    _ => (
                        label,
                        500_000.0,
                        1e6,
                        col(&[300_000.0]),
                        Some(1e6),
                        Some(part),
                    ),
                });
            }
        }
    }
    v
}

fn pcg_refusals() -> Vec<Case> {
    let amount = "Returned, Entitlement, Benchmark and Remuneration must each be one number, 0 or more and under 10,000,000,000.";
    let base = "Entitlement must be above 0 and at least Returned: the IPP's share is part of it (para 82).";
    let tax = "TaxPaid must be 1 or 2 columns of numbers (para 85(a) and (b)), each 0 or more, the total under 10,000,000,000.";
    let bench = "Benchmark must be above 0, and Remuneration needs a Benchmark (para 100).";
    [
        ("negative", "-1,600000,{1}", amount),
        ("too_large", "1E10,1E10,{1}", amount),
        ("text", "\"1\",600000,{1}", amount),
        ("two_cells", "{1,2},600000,{1}", amount),
        ("no_entitlement", "0,0,{1}", base),
        ("above_entitlement", "600000.01,600000,{1}", base),
        ("three_columns", "1,600000,{1,2,3}", tax),
        ("negative_tax", "1,600000,{1;-1}", tax),
        ("tax_total", "1,600000,{6E9;6E9}", tax),
        ("zero_benchmark", "1,600000,{1},0", bench),
        ("remuneration_alone", "1,600000,{1},,5", bench),
    ]
    .into_iter()
    .map(|(id, args, message)| {
        case(
            format!("pcg_2021_4_refuses_{id}"),
            format!("=oz.ProfitAllocationλ({args})"),
            one(text(message)),
        )
    })
    .collect()
}

fn pcg_cases() -> Vec<Case> {
    let mut cases: Vec<Case> = pcg_vectors().iter().map(pcg_case).collect();
    cases.extend(pcg_refusals());
    cases
}

/// One income year of a Division 296 projection: the year it ends, total superannuation
/// earnings, the balances just before its start and at its end, and the CPI index number
/// for the December quarter before it.
struct D296Year {
    year: i64,
    earnings: f64,
    opening: f64,
    closing: f64,
    cpi: f64,
}

const fn d296(year: i64, earnings: f64, opening: f64, closing: f64, cpi: f64) -> D296Year {
    D296Year {
        year,
        earnings,
        opening,
        closing,
        cpi,
    }
}

/// ITAA 1997 s 960-285(5) and (6): the indexation factor in thousandths, the reference
/// quarter's index number over the base quarter's, half up in the fourth place, worked on
/// whole thousandths of each number so a half thousandth is exact.
fn d296_factor(cpi: f64, base: f64) -> i64 {
    let thousandths = |x: f64| (x * 1000.0).round() as i64;
    let (a, b) = (thousandths(cpi), thousandths(base));
    (2000 * a + b) / (2 * b)
}

/// s 960-285(2)(b): round down to the nearest multiple of the rounding amount.
const fn d296_round_down(amount: i64, rounding: i64) -> i64 {
    amount / rounding * rounding
}

/// s 960-285(2) to (4): the 2026-27 amount times the factor, rounded down; no indexation
/// at a factor of 1 or less.
const fn d296_indexed(base_amount: i64, rounding: i64, factor: i64) -> i64 {
    if factor <= 1000 {
        return base_amount;
    }
    d296_round_down(base_amount * factor / 1000, rounding)
}

/// A projection year's large and very large thresholds, reference amount (ss 296-40(2)
/// and 296-45(2); the closing balance for 2026-27 under transitional s 296-1(2)), the 2
/// percentages and the tax (Imposition Act s 5), as the function computes them.
fn d296_row(y: &D296Year, base: f64) -> [f64; 6] {
    let later = y.year > 2027;
    let factor = if later {
        d296_factor(y.cpi, base)
    } else {
        1000
    };
    let large = d296_indexed(3_000_000, 150_000, factor) as f64;
    let very_large = d296_indexed(10_000_000, 500_000, factor) as f64;
    let reference = if later {
        y.opening.max(y.closing)
    } else {
        y.closing
    };
    let s1 = division_296_percentage(reference, large);
    let s2 = division_296_percentage(reference, very_large);
    let tax = if y.earnings > 0.0 {
        y.earnings * (15.0 * s1 + 10.0 * s2) / 10_000.0
    } else {
        0.0
    };
    [large, very_large, reference, s1, s2, tax]
}

/// One-year projection vectors (id, base quarter CPI, year): the Explanatory
/// Memorandum's examples 1.1 (Jordan) and 1.2 (Kelly) for 2026-27 and 1.3 (Kenny) for
/// 2027-28, then hand-worked indexation cases. Kenny's earnings and CPI figures are
/// supplied (the example gives only his balances, both under $3 million, so any earnings
/// and any factor give nil).
const D296_ONE_YEAR: [(&str, f64, D296Year); 12] = [
    (
        "em_1_1_jordan",
        140.0,
        d296(2027, 100_000.0, 0.0, 4_000_000.0, 0.0),
    ),
    (
        "em_1_2_kelly",
        140.0,
        d296(2027, 500_000.0, 0.0, 12_000_000.0, 0.0),
    ),
    (
        "em_1_3_kenny",
        140.0,
        d296(2028, 10_000.0, 150_000.0, 170_000.0, 140.0),
    ),
    (
        "factor_1_05",
        140.0,
        d296(2028, 100_000.0, 3_500_000.0, 3_200_000.0, 147.0),
    ),
    (
        "factor_below_step",
        200.0,
        d296(2028, 100_000.0, 3_500_000.0, 3_200_000.0, 209.8),
    ),
    (
        "factor_half_thousandth",
        200.0,
        d296(2028, 100_000.0, 3_500_000.0, 3_200_000.0, 219.9),
    ),
    (
        "not_indexed_at_or_below_1",
        140.0,
        d296(2028, 100_000.0, 3_500_000.0, 3_200_000.0, 139.0),
    ),
    (
        "very_large_indexed",
        140.0,
        d296(2028, 500_000.0, 12_000_000.0, 11_500_000.0, 154.0),
    ),
    (
        "greater_of_balances",
        140.0,
        d296(2028, 100_000.0, 3_500_000.0, 2_900_000.0, 140.0),
    ),
    (
        "2027_ignores_opening",
        140.0,
        d296(2027, 100_000.0, 5_000_000.0, 2_900_000.0, 0.0),
    ),
    (
        "negative_earnings",
        140.0,
        d296(2029, -50_000.0, 5_000_000.0, 5_000_000.0, 150.0),
    ),
    (
        "at_indexed_threshold",
        140.0,
        d296(2028, 100_000.0, 3_150_000.0, 3_000_000.0, 147.0),
    ),
];

/// Every projection vector: the one-year vectors, then a CPI fall over 2 years and 10
/// years from 2026-27.
fn d296_vectors() -> Vec<(&'static str, f64, Vec<D296Year>)> {
    let ten: Vec<D296Year> = (0..10)
        .map(|i| {
            let closing = 4_000_000.0 + 500_000.0 * i as f64;
            let cpi = if i == 0 { 0.0 } else { 140.0 + 3.5 * i as f64 };
            d296(2027 + i, 200_000.0, closing - 500_000.0, closing, cpi)
        })
        .collect();
    let fall = vec![
        d296(2028, 100_000.0, 3_500_000.0, 3_500_000.0, 148.4),
        d296(2029, 100_000.0, 3_500_000.0, 3_500_000.0, 145.6),
    ];
    let mut vectors: Vec<_> = D296_ONE_YEAR
        .into_iter()
        .map(|(id, base, year)| (id, base, vec![year]))
        .collect();
    vectors.push(("cpi_fall_lowers_threshold", 140.0, fall));
    vectors.push(("ten_years", 140.0, ten));
    vectors
}

fn d296_formula(base: f64, years: &[D296Year]) -> String {
    let join = |f: &dyn Fn(&D296Year) -> String| years.iter().map(f).collect::<Vec<_>>().join(";");
    format!(
        "=oz.Division296Projectionλ({{{}}},{{{}}},{{{}}},{{{}}},{{{}}},{base})",
        join(&|y| y.earnings.to_string()),
        join(&|y| y.opening.to_string()),
        join(&|y| y.closing.to_string()),
        join(&|y| y.year.to_string()),
        join(&|y| y.cpi.to_string()),
    )
}

fn d296_case(id: &str, base: f64, years: &[D296Year]) -> Case {
    let mut grid = vec![Json::Array(
        [
            "Income year",
            "Thresholds",
            "Large threshold",
            "Very large threshold",
            "Reference amount",
            "Large share %",
            "Very large share %",
            "Division 296 tax",
        ]
        .map(text)
        .to_vec(),
    )];
    for y in years {
        let basis = if y.year > 2027 {
            "Projected from the CPI given"
        } else {
            "Enacted"
        };
        let mut cells = vec![float(y.year as f64), text(basis)];
        cells.extend(d296_row(y, base).map(float));
        grid.push(Json::Array(cells));
    }
    case(
        format!("division_296_projection_{id}"),
        d296_formula(base, years),
        Json::Array(grid),
    )
}

fn d296_refusals() -> Vec<Case> {
    let shape = "TotalSuperEarnings must be one column, with OpeningBalance, ClosingBalance, IncomeYear and DecemberCPI the same shape, and BaseCPI one value.";
    let year = "IncomeYear must be a whole year from 2027 (the year 2026-27 ends) to 9999.";
    let amount = "Each earnings amount must be a number under 10,000,000,000,000 either way, and each balance a number from 0 to under that; the opening balance is needed after 2026-27.";
    let cpi = "After 2026-27, DecemberCPI and BaseCPI must be index numbers above 0 and under 10,000, to at most 3 decimal places.";
    [
        ("rows", "{1;2},{0},{1;1},{2027;2027}", shape),
        ("two_columns", "{1,2},{0,0},{1,1},{2027,2027}", shape),
        ("earnings_columns", "{1,2},{0},{1},{2027}", shape),
        ("opening_columns", "{1},{0,0},{1},{2027}", shape),
        ("closing_rows", "{1;1},{0;0},{1},{2027;2027}", shape),
        ("year_rows", "{1;1},{0;0},{1;1},{2028},{140;140},140", shape),
        ("cpi_rows", "{1;1},{0;0},{1;1},{2028;2029},{140},140", shape),
        ("two_bases", "{1},{0},{1},{2028},{140},{140;150}", shape),
        ("base_columns", "{1},{0},{1},{2028},{140},{140,150}", shape),
        ("year_2026", "{1},{0},{1},{2026}", year),
        ("part_year", "{1},{0},{1},{2027.5}", year),
        ("text_year", "{1},{0},{1},{\"2027\"}", year),
        ("year_10000", "{1},{0},{1},{10000},{140},140", year),
        ("error_year", "{1},{0},{1},{#N/A}", year),
        ("text_earnings", "{\"1\"},{0},{1},{2027}", amount),
        ("negative_balance", "{1},{0},{-1},{2027}", amount),
        ("huge_earnings", "{1E13},{0},{1},{2027}", amount),
        ("huge_balance", "{1},{0},{1E13},{2027}", amount),
        ("blank_closing", "{1},{0},Z1,{2027}", amount),
        (
            "no_opening_later",
            "{1},{\"\"},{1},{2028},{140},140",
            amount,
        ),
        ("no_cpi", "{1},{0},{1},{2028}", cpi),
        ("no_base", "{1},{0},{1},{2028},{140}", cpi),
        ("zero_base", "{1},{0},{1},{2028},{140},0", cpi),
        ("four_places", "{1},{0},{1},{2028},{140.0001},140", cpi),
        ("zero_cpi", "{1},{0},{1},{2028},{0},140", cpi),
        ("cpi_10000", "{1},{0},{1},{2028},{10000},140", cpi),
        ("base_four_places", "{1},{0},{1},{2028},{140},140.0001", cpi),
        ("error_base", "{1},{0},{1},{2028},{140},#N/A", cpi),
    ]
    .into_iter()
    .map(|(id, args, message)| {
        case(
            format!("division_296_projection_refuses_{id}"),
            format!("=oz.Division296Projectionλ({args})"),
            one(text(message)),
        )
    })
    .collect()
}

fn d296_projection_cases() -> Vec<Case> {
    let mut cases: Vec<Case> = d296_vectors()
        .iter()
        .map(|(id, base, years)| d296_case(id, *base, years))
        .collect();
    cases.extend(d296_refusals());
    cases
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PsiLimb {
    Met,
    NotMet,
    Unknown,
}

fn psi_row_status(a: PsiLimb, b: PsiLimb, c: PsiLimb) -> PsiLimb {
    if a == PsiLimb::NotMet || b == PsiLimb::NotMet || c == PsiLimb::NotMet {
        PsiLimb::NotMet
    } else if a == PsiLimb::Met && b == PsiLimb::Met && c == PsiLimb::Met {
        PsiLimb::Met
    } else {
        PsiLimb::Unknown
    }
}

struct PsiSummary {
    met_c: i64,
    not_c: i64,
    unk_c: i64,
    met_miss: bool,
    not_miss: bool,
    unk_miss: bool,
    miss_count: i64,
}

fn psi_summarise(rows: &[(Option<f64>, PsiLimb, PsiLimb, PsiLimb)]) -> PsiSummary {
    let mut s = PsiSummary {
        met_c: 0,
        not_c: 0,
        unk_c: 0,
        met_miss: false,
        not_miss: false,
        unk_miss: false,
        miss_count: 0,
    };
    for &(amt, a, b, c) in rows {
        let status = psi_row_status(a, b, c);
        if amt.is_none() || status == PsiLimb::Unknown {
            s.miss_count += 1;
        }
        let cents = amt.map_or(0, |v| (v * 100.0).round() as i64);
        match status {
            PsiLimb::Met => {
                s.met_c += cents;
                s.met_miss |= amt.is_none();
            }
            PsiLimb::NotMet => {
                s.not_c += cents;
                s.not_miss |= amt.is_none();
            }
            PsiLimb::Unknown => {
                s.unk_c += cents;
                s.unk_miss |= amt.is_none();
            }
        }
    }
    s
}

fn psi_expected(rows: &[(Option<f64>, PsiLimb, PsiLimb, PsiLimb)]) -> Json {
    let s = psi_summarise(rows);
    let any_amt_miss = s.met_miss || s.not_miss || s.unk_miss;
    let total_c = s.met_c + s.not_c + s.unk_c;
    let amt_cell = |miss: bool, c: i64| {
        if miss {
            text("Unknown")
        } else {
            float(c as f64 / 100.0)
        }
    };
    let (total_cell, met_share, max_share, outcome) = if any_amt_miss {
        (text("Unknown"), text("Unknown"), text("Unknown"), "Unknown")
    } else {
        let out = if 4 * s.met_c >= 3 * total_c {
            "Passed"
        } else if 4 * (s.met_c + s.unk_c) < 3 * total_c {
            "Failed"
        } else {
            "Unknown"
        };
        (
            float(total_c as f64 / 100.0),
            float(s.met_c as f64 / total_c as f64),
            float((s.met_c + s.unk_c) as f64 / total_c as f64),
            out,
        )
    };
    Json::Array(vec![
        Json::Array(vec![text("Item"), text("Value")]),
        Json::Array(vec![text("Total PSI"), total_cell]),
        Json::Array(vec![text("Met PSI"), amt_cell(s.met_miss, s.met_c)]),
        Json::Array(vec![text("Not met PSI"), amt_cell(s.not_miss, s.not_c)]),
        Json::Array(vec![text("Unknown PSI"), amt_cell(s.unk_miss, s.unk_c)]),
        Json::Array(vec![text("Met share"), met_share]),
        Json::Array(vec![text("Max possible share"), max_share]),
        Json::Array(vec![
            text("Missing-fact contracts"),
            float(s.miss_count as f64),
        ]),
        Json::Array(vec![text("Results test (s 87-18)"), text(outcome)]),
    ])
}

fn psi_refusal_cases() -> Vec<Case> {
    vec![
        case(
            "psi_results_test_refuses_bad_flag",
            "=oz.PSIResultsTestλ(100000,\"Yes\",TRUE,TRUE)",
            one(text(VALUE)),
        ),
        case(
            "psi_results_test_refuses_zero_total",
            "=oz.PSIResultsTestλ(0,TRUE,TRUE,TRUE)",
            one(text(NUM)),
        ),
        case(
            "psi_results_test_propagates_na",
            "=oz.PSIResultsTestλ(#N/A,TRUE,TRUE,TRUE)",
            one(text(NA)),
        ),
    ]
}

fn psi_results_test_cases() -> Vec<Case> {
    use PsiLimb::{Met, NotMet, Unknown};
    let mut out = vec![
        case(
            "psi_results_test_exact_75_percent",
            "=oz.PSIResultsTestλ({75000;25000},{TRUE;TRUE},{TRUE;TRUE},{TRUE;FALSE})",
            psi_expected(&[
                (Some(75_000.0), Met, Met, Met),
                (Some(25_000.0), Met, Met, NotMet),
            ]),
        ),
        case(
            "psi_results_test_cent_exact_75_percent",
            "=oz.PSIResultsTestλ({25000.01;25000.01;24999.98;25000},{TRUE;TRUE;TRUE;FALSE},{TRUE;TRUE;TRUE;FALSE},{TRUE;TRUE;TRUE;FALSE})",
            psi_expected(&[
                (Some(25_000.01), Met, Met, Met),
                (Some(25_000.01), Met, Met, Met),
                (Some(24_999.98), Met, Met, Met),
                (Some(25_000.0), NotMet, NotMet, NotMet),
            ]),
        ),
        case(
            "psi_results_test_decisive_unknown",
            "=oz.PSIResultsTestλ({60000;40000},{TRUE;TRUE},{TRUE;\"Unknown\"},{TRUE;TRUE})",
            psi_expected(&[
                (Some(60_000.0), Met, Met, Met),
                (Some(40_000.0), Met, Unknown, Met),
            ]),
        ),
        case(
            "psi_results_test_blank_limb_cell",
            "=oz.PSIResultsTestλ(60000,TRUE,Z1,TRUE)",
            psi_expected(&[(Some(60_000.0), Met, Unknown, Met)]),
        ),
        case(
            "psi_results_test_blank_amount_cell",
            "=oz.PSIResultsTestλ(Z1,TRUE,TRUE,TRUE)",
            psi_expected(&[(None, Met, Met, Met)]),
        ),
    ];
    out.extend(psi_unknown_edge_cases());
    out.extend(psi_refusal_cases());
    out
}

fn psi_unknown_edge_cases() -> Vec<Case> {
    use PsiLimb::{Met, NotMet, Unknown};
    vec![
        case(
            "psi_results_test_non_decisive_unknown_passes",
            "=oz.PSIResultsTestλ({80000;20000},{TRUE;TRUE},{TRUE;\"\"},{TRUE;TRUE})",
            psi_expected(&[
                (Some(80_000.0), Met, Met, Met),
                (Some(20_000.0), Met, Unknown, Met),
            ]),
        ),
        case(
            "psi_results_test_non_decisive_unknown_fails",
            "=oz.PSIResultsTestλ({50000;30000;20000},{TRUE;FALSE;TRUE},{TRUE;\"Unknown\";\" UNKNOWN \"},{TRUE;TRUE;TRUE})",
            psi_expected(&[
                (Some(50_000.0), Met, Met, Met),
                (Some(30_000.0), NotMet, Unknown, Met),
                (Some(20_000.0), Met, Unknown, Met),
            ]),
        ),
    ]
}

fn mr_serial(d: Date) -> i64 {
    serial(d.year(), d.month(), d.day())
}

fn mr_edate_72(d: Date) -> Date {
    let year = d.year() + 6;
    if d.month() == 2 && d.day() == 29 {
        date(year, 2, 28)
    } else {
        date(year, d.month(), d.day())
    }
}

struct MrSpec<'a> {
    acquired: Date,
    sold: Date,
    gain_cents: i64,
    moved_in: Option<Date>,
    practicable: bool,
    absences: &'a [(Date, Date, bool, bool)],
    part: Option<(i64, Date, Date)>,
}

fn mr_mark_absences(
    start: i64,
    absences: &[(Date, Date, bool, bool)],
    main: &mut [bool],
    income: &mut [bool],
) -> bool {
    let (mut prev_to, mut left, mut capped, mut allow, mut rented) =
        (None, None, false, 0i64, 0i64);
    for &(from, to, is_rented, choose) in absences {
        let (f, t) = (mr_serial(from), mr_serial(to));
        if prev_to.is_none_or(|p: i64| f != p + 1) {
            if left.is_some() {
                capped |= rented > allow;
            }
            left = None;
        }
        let (lo, hi) = ((f - start) as usize, (t - start) as usize);
        if is_rented {
            income[lo..=hi].fill(true);
        }
        if !choose {
            main[lo..=hi].fill(false);
        } else if is_rented {
            if left.is_none() {
                allow = mr_serial(mr_edate_72(from)) - f + 1;
                left = Some(allow);
                rented = 0;
            }
            let len = t - f + 1;
            let cov = left.unwrap().min(len);
            rented += len;
            main[lo + cov as usize..=hi].fill(false);
            left = Some(left.unwrap() - cov);
        }
        prev_to = Some(t);
    }
    capped || (left.is_some() && rented > allow)
}

fn mr_expected(spec: &MrSpec<'_>) -> Json {
    let (start, end) = (mr_serial(spec.acquired), mr_serial(spec.sold));
    let moved_in = mr_serial(spec.moved_in.unwrap_or(spec.acquired));
    let total = (end - start + 1) as usize;
    let (mut main, mut income) = (vec![true; total], vec![false; total]);
    if !spec.practicable && moved_in > start {
        main[..(moved_in - start) as usize].fill(false);
    }
    let capped = mr_mark_absences(start, spec.absences, &mut main, &mut income);
    let (bp, pf, pt) = spec.part.map_or((0, end + 1, end), |(p, f, t)| {
        (p, mr_serial(f), mr_serial(t))
    });
    if bp > 0 {
        income[(pf - start) as usize..=(pt - start) as usize].fill(true);
    }
    let first = income.iter().position(|&x| x);
    let inc_non_ex = bp > 0 || income.iter().zip(&main).any(|(&u, &m)| u && !m);
    let main_bef = first.is_some_and(|i| i > 0 && main[..i].iter().all(|&m| m));
    let reset = first
        .filter(|&i| inc_non_ex && main_bef && start + i as i64 > mr_serial(date(1996, 8, 20)));
    let offset = reset.unwrap_or(0);
    let own = (total - offset) as i64;
    let non_main = main[offset..].iter().filter(|&&m| !m).count() as i64;
    let part_days = (offset..total)
        .filter(|&i| main[i] && start + i as i64 >= pf && start + i as i64 <= pt)
        .count() as i64;
    let num = non_main * 10_000 + part_days * bp;
    let den = own * 10_000;
    let tax_share = num as f64 / den as f64;
    let tax_cents = if num == 0 {
        0
    } else if num == den {
        spec.gain_cents
    } else {
        (spec.gain_cents as f64 * tax_share).round() as i64
    };
    mr_grid(
        own,
        non_main,
        part_days,
        reset.map(|i| start + i as i64),
        spec.absences.is_empty(),
        capped,
        tax_share,
        tax_cents,
        spec.gain_cents,
    )
}

#[allow(clippy::too_many_arguments)]
fn mr_grid(
    own: i64,
    non_main: i64,
    part_days: i64,
    reset: Option<i64>,
    no_absences: bool,
    capped: bool,
    tax_share: f64,
    tax_cents: i64,
    gain_cents: i64,
) -> Json {
    let reset_cell = reset.map_or_else(|| text("Not applicable"), |d| float(d as f64));
    let cap_note = if no_absences {
        "No absences"
    } else if capped {
        "Capped (ATO ex 72)"
    } else {
        "Not capped"
    };
    Json::Array(vec![
        Json::Array(vec![text("Item"), text("Value")]),
        Json::Array(vec![text("Ownership days"), float(own as f64)]),
        Json::Array(vec![
            text("Main residence days"),
            float((own - non_main) as f64),
        ]),
        Json::Array(vec![
            text("Non-main residence days"),
            float(non_main as f64),
        ]),
        Json::Array(vec![text("Part income-use days"), float(part_days as f64)]),
        Json::Array(vec![text("s 118-192 reset date"), reset_cell]),
        Json::Array(vec![text("Absence 6-year cap"), text(cap_note)]),
        Json::Array(vec![text("Taxable share"), float(tax_share)]),
        Json::Array(vec![text("Exempt share"), float(1.0 - tax_share)]),
        Json::Array(vec![
            text("Taxable capital gain"),
            float(tax_cents as f64 / 100.0),
        ]),
        Json::Array(vec![
            text("Exempt capital gain"),
            float((gain_cents - tax_cents) as f64 / 100.0),
        ]),
    ])
}

fn mr_refusal_cases() -> Vec<Case> {
    vec![
        case(
            "main_residence_cgt_refuses_ex72_80_boundary",
            "=oz.MainResidenceCGTλ(DATE(2018,7,1),DATE(2026,7,1),400000,,,HSTACK(DATE(2020,7,1),DATE(2026,7,1),TRUE,TRUE))",
            one(text(NUM)),
        ),
        case(
            "main_residence_cgt_refuses_leap_boundary",
            "=oz.MainResidenceCGTλ(DATE(2018,1,1),DATE(2026,6,30),300000,,,HSTACK(DATE(2020,2,29),DATE(2026,3,1),TRUE,TRUE))",
            one(text(NUM)),
        ),
        case(
            "main_residence_cgt_refuses_s118_190_3",
            "=oz.MainResidenceCGTλ(DATE(2018,1,1),DATE(2026,6,30),400000,,,HSTACK(DATE(2020,1,1),DATE(2024,12,31),FALSE,TRUE),0.25,DATE(2021,1,1),DATE(2023,12,31))",
            one(text(NUM)),
        ),
        case(
            "main_residence_cgt_refuses_1996_08_20",
            "=oz.MainResidenceCGTλ(DATE(1990,1,1),DATE(2026,6,30),900000,,,HSTACK(DATE(1996,8,20),DATE(2005,12,31),TRUE,TRUE))",
            one(text(NUM)),
        ),
        case(
            "main_residence_cgt_refuses_bad_flag",
            "=oz.MainResidenceCGTλ(DATE(2018,7,1),DATE(2026,6,30),400000,,,HSTACK(DATE(2021,7,1),DATE(2026,6,30),\"Yes\",TRUE))",
            one(text(VALUE)),
        ),
        case(
            "main_residence_cgt_propagates_na",
            "=oz.MainResidenceCGTλ(#N/A,DATE(2026,6,30),400000)",
            one(text(NA)),
        ),
    ]
}

fn mr_absence_cases() -> Vec<Case> {
    vec![
        case(
            "main_residence_cgt_full_exemption",
            "=oz.MainResidenceCGTλ(DATE(2018,7,1),DATE(2026,6,30),400000)",
            mr_expected(&MrSpec {
                acquired: date(2018, 7, 1),
                sold: date(2026, 6, 30),
                gain_cents: 40_000_000,
                moved_in: None,
                practicable: true,
                absences: &[],
                part: None,
            }),
        ),
        case(
            "main_residence_cgt_within_six_years",
            "=oz.MainResidenceCGTλ(DATE(2018,7,1),DATE(2026,6,30),400000,,,HSTACK(DATE(2021,7,1),DATE(2026,6,30),TRUE,TRUE))",
            mr_expected(&MrSpec {
                acquired: date(2018, 7, 1),
                sold: date(2026, 6, 30),
                gain_cents: 40_000_000,
                moved_in: None,
                practicable: true,
                absences: &[(date(2021, 7, 1), date(2026, 6, 30), true, true)],
                part: None,
            }),
        ),
        case(
            "main_residence_cgt_capped_with_s118_192",
            "=oz.MainResidenceCGTλ(DATE(2015,7,1),DATE(2026,6,30),500000,,,HSTACK(DATE(2018,7,1),DATE(2026,6,30),TRUE,TRUE))",
            mr_expected(&MrSpec {
                acquired: date(2015, 7, 1),
                sold: date(2026, 6, 30),
                gain_cents: 50_000_000,
                moved_in: None,
                practicable: true,
                absences: &[(date(2018, 7, 1), date(2026, 6, 30), true, true)],
                part: None,
            }),
        ),
    ]
}

fn mr_clock_cases() -> Vec<Case> {
    vec![
        case(
            "main_residence_cgt_return_resets_clock",
            "=oz.MainResidenceCGTλ(DATE(2012,1,1),DATE(2026,6,30),600000,,,VSTACK(HSTACK(DATE(2014,1,1),DATE(2018,12,31),TRUE,TRUE),HSTACK(DATE(2020,1,1),DATE(2024,12,31),TRUE,TRUE)))",
            mr_expected(&MrSpec {
                acquired: date(2012, 1, 1),
                sold: date(2026, 6, 30),
                gain_cents: 60_000_000,
                moved_in: None,
                practicable: true,
                absences: &[
                    (date(2014, 1, 1), date(2018, 12, 31), true, true),
                    (date(2020, 1, 1), date(2024, 12, 31), true, true),
                ],
                part: None,
            }),
        ),
        case(
            "main_residence_cgt_contiguous_merge",
            "=oz.MainResidenceCGTλ(DATE(2014,1,1),DATE(2026,6,30),450000,,,VSTACK(HSTACK(DATE(2016,1,1),DATE(2019,12,31),TRUE,TRUE),HSTACK(DATE(2020,1,1),DATE(2020,12,31),FALSE,TRUE),HSTACK(DATE(2021,1,1),DATE(2023,12,31),TRUE,TRUE)))",
            mr_expected(&MrSpec {
                acquired: date(2014, 1, 1),
                sold: date(2026, 6, 30),
                gain_cents: 45_000_000,
                moved_in: None,
                practicable: true,
                absences: &[
                    (date(2016, 1, 1), date(2019, 12, 31), true, true),
                    (date(2020, 1, 1), date(2020, 12, 31), false, true),
                    (date(2021, 1, 1), date(2023, 12, 31), true, true),
                ],
                part: None,
            }),
        ),
    ]
}

fn mr_part_use_cases() -> Vec<Case> {
    vec![
        case(
            "main_residence_cgt_part_income_use",
            "=oz.MainResidenceCGTλ(DATE(2018,1,1),DATE(2026,6,30),400000,,,,0.2,DATE(2021,7,1),DATE(2026,6,30))",
            mr_expected(&MrSpec {
                acquired: date(2018, 1, 1),
                sold: date(2026, 6, 30),
                gain_cents: 40_000_000,
                moved_in: None,
                practicable: true,
                absences: &[],
                part: Some((2000, date(2021, 7, 1), date(2026, 6, 30))),
            }),
        ),
        case(
            "main_residence_cgt_late_move_in_blocks_192",
            "=oz.MainResidenceCGTλ(DATE(2018,1,1),DATE(2026,6,30),400000,DATE(2019,1,1),FALSE,HSTACK(DATE(2022,1,1),DATE(2026,6,30),TRUE,FALSE))",
            mr_expected(&MrSpec {
                acquired: date(2018, 1, 1),
                sold: date(2026, 6, 30),
                gain_cents: 40_000_000,
                moved_in: Some(date(2019, 1, 1)),
                practicable: false,
                absences: &[(date(2022, 1, 1), date(2026, 6, 30), true, false)],
                part: None,
            }),
        ),
    ]
}

fn main_residence_cgt_cases() -> Vec<Case> {
    [
        mr_absence_cases(),
        mr_clock_cases(),
        mr_part_use_cases(),
        mr_refusal_cases(),
    ]
    .concat()
}

fn cases() -> Vec<Case> {
    let periods = [
        variance_cases(),
        year_to_date_cases(),
        financial_period_cases(),
        refusal_cases(),
    ];
    [
        lease_cases(),
        loan_cases(),
        ato_cases(),
        rate_cases(),
        periods.concat(),
        balancing_adjustment_cases(),
        division_296_cases(),
        d296_projection_cases(),
        lump_sum_arrears_cases(),
        income_test_cases(),
        pcg_cases(),
        psi_results_test_cases(),
        main_residence_cgt_cases(),
    ]
    .concat()
}

/// `json.dumps(CASES, ensure_ascii=False, indent=2) + "\n"`.
fn cases_json() -> String {
    let cases = cases()
        .into_iter()
        .map(|(id, formula, expected)| {
            Json::Object(vec![
                ("id".into(), Json::Str(id)),
                ("formula".into(), Json::Str(formula)),
                ("expected".into(), expected),
            ])
        })
        .collect();
    pyjson::dumps(&Json::Array(cases), false) + "\n"
}

/// `math.isclose(got, want, rel_tol=1e-9, abs_tol=1e-6)`, or equality when either is text.
fn close(got: &Json, want: &Json) -> bool {
    if matches!(got, Json::Str(_)) || matches!(want, Json::Str(_)) {
        return got == want;
    }
    let (a, b) = (number(got), number(want));
    if a == b {
        return true;
    }
    if a.is_infinite() || b.is_infinite() {
        return false;
    }
    let diff = (b - a).abs();
    diff <= 1e-9 * b.abs() || diff <= 1e-9 * a.abs() || diff <= 1e-6
}

/// `close`, and for a Division 7A schedule, whose money the LAMBDA rounds to the cent, the
/// same cents too: above $10 million `close`'s relative 1e-9 would let a cent through.
fn cell_matches(id: &str, got: &Json, want: &Json) -> bool {
    close(got, want)
        && (!(id.starts_with("div7a_schedule_") || id.starts_with("division_296_projection_"))
            || matches!(got, Json::Str(_))
            || cent(number(got)) == cent(number(want)))
}

fn load(text: &str) -> Json {
    pyjson::loads(text).unwrap_or_else(|e| panic!("{}", e.0))
}

fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("no {key}"))
}

fn list(value: &Json) -> &[Json] {
    match value {
        Json::Array(items) => items,
        other => panic!("{} is not a list", other.repr()),
    }
}

#[test]
fn the_committed_cases_are_this_module_s_cases() {
    assert_eq!(read(CASES), cases_json());
}

#[test]
#[ignore = "writes tools/tests/fixtures/cross-checks-cases.json"]
fn write_the_cases() {
    common::write_bytes(&root().join(CASES), cases_json().as_bytes())
        .unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn the_income_test_measures_by_hand() {
    // The formula mirror agrees with every hand-worked literal in `INCOME_EXPECTED`.
    for (c, expected) in [INCOME_ALL, INCOME_ONLY, INCOME_FLOOR, INCOME_57A]
        .into_iter()
        .zip(INCOME_EXPECTED)
    {
        let got: Vec<f64> = INCOME_MEASURES.iter().map(|m| income_test(m, c)).collect();
        assert_eq!(got, expected);
    }
}

#[test]
fn the_hand_checks_behind_the_references() {
    // 1 a year for 3 years at 6%: 1/1.06 + 1/1.06^2 + 1/1.06^3 = 2.673012
    assert!(almost_equal(annuity(0.06, 3), 2.673_011_9, 6));
    assert_eq!(annuity(0.0, 4), 4.0);
    // 100 at 10% over 2 years: 100 / 1.735537 = 57.619048
    assert!(almost_equal(level_payment(100.0, 0.1, 2), 57.619_047_6, 6));
    // The unwound liability ends at nil and its interest is payments less the opening.
    let rows = unwind(100.0 * annuity(0.05, 3), &[100; 3], 0.05);
    let rows: Vec<Vec<f64>> = list(&rows)
        .iter()
        .map(|row| list(row).iter().map(number).collect())
        .collect();
    let closing = *rows[3].last().expect("a closing balance");
    assert!(almost_equal(closing, 0.0, 9), "{closing}");
    let interest: f64 = rows[2].iter().sum();
    assert!(almost_equal(interest, 300.0 - rows[0][0], 9), "{interest}");
    assert_eq!(remeasure(30.0, 0.0, 50.0, 4.0), [30.0, -20.0, 0.0, -16.0]);
    assert_eq!(serial(2026, 1, 1), 46023);
    // The ATO guide's Andrew: (600 - 700) less 120/300 of it is -60.
    assert_eq!(balancing_adjustment(600.0, 700.0, 120.0, 300.0), -60.0);
    assert_eq!(balancing_adjustment(5000.0, 2000.0, 800.0, 800.0), 0.0);
    assert_eq!(balancing_adjustment(1300.0, 1200.0, 0.0, 0.0), 100.0);
    // 500,000 / 3,500,000 = 14.2857% rounds to 14.29%; at 12.5m the shares are 76% and 20%.
    assert_eq!(division_296_percentage(3_500_000.0, 3_000_000.0), 14.29);
    // 840,000 / 3,840,000 = 21.875% exactly: up from 5 in the third gives 21.88%.
    assert_eq!(division_296_percentage(3_840_000.0, 3_000_000.0), 21.88);
    assert_eq!(division_296(100_000.0, 3_840_000.0), 3_282.0);
    assert_eq!(division_296(500_000.0, 12_500_000.0), 67_000.0);
    assert_eq!(division_296(100_000.0, 3_000_000.0), 0.0);
    // Own worked case on the ATO's Anthony, 2016-17 taxable income assumed at $100,000:
    // $43,979 at 45% in 2025-26 ($19,790.55) less at 37% in 2016-17 ($16,272.23) is
    // $3,518.32; the ATO drops the cents from each tax ($19,790 less $16,272) and shows
    // $3,518, 32 cents less; rounding each to the nearest dollar would give $3,519.
    // 664 / 2,500 = 0.2656 raises to 0.266, 663.73 / 2,500 = 0.265492 stays 0.265.
    let anthony = lump_sum_arrears(314_166, 202_935, 2026, &[(2017, 43_979, 100_000)]);
    assert!((anthony - 3_518.32).abs() < 1e-9, "{anthony}");
    assert_eq!(
        (arrears_rate(664_000, 2_500), arrears_rate(663_730, 2_500)),
        (266, 265)
    );
    assert_eq!(resident_tax(190_000, 2026), 51_638_000);
    assert_eq!(
        resident_tax(250_000, 2016) - resident_tax(200_000, 2016),
        23_500_000
    );
    assert_eq!(
        lump_sum_arrears(55_001, 55_001, 2026, &[(2024, 5_000, 40_000)]),
        0.0
    );
}

/// The rows of one schedule case as numbers.
fn grid(cases: &[Case], label: &str) -> Vec<Vec<f64>> {
    let (_, _, rows) = cases
        .iter()
        .find(|(id, _, _)| id == &format!("div7a_schedule_{label}"))
        .expect("a schedule case");
    list(rows)
        .iter()
        .map(|row| list(row).iter().map(number).collect())
        .collect()
}

#[test]
fn the_div7a_schedule_by_hand() {
    let cases = div7a_schedule_cases();
    // The ATO's example row for row to the cent: 5.95% on 75,000 x 61/365, 55,000 x
    // 272/365 and 47,000 x 32/365 is 745.79 + 2,438.68 + 245.17 = 3,429.64, closing
    // 50,429.64; then 2016's minimum of 10,078.96 with nothing paid all falls short.
    let ato = grid(&cases, "ato");
    assert_eq!(ato.len(), 2);
    let to_the_cent = |row: &[f64], want: [f64; 11]| {
        assert!(
            row.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-9),
            "{row:?}"
        );
    };
    to_the_cent(
        &ato[0],
        [
            2015.0, 75_000.0, 0.0595, 7.0, 55_000.0, 9_834.92, 28_000.0, 3_429.64, 24_570.36, 0.0,
            50_429.64,
        ],
    );
    to_the_cent(
        &ato[1],
        [
            2016.0, 50_429.64, 0.0545, 6.0, 50_429.64, 10_078.96, 0.0, 2_748.42, 0.0, 10_078.96,
            50_429.64,
        ],
    );
    // 8.27% on 100,000 x 244/366 and 80,000 x 122/366: 5,513.33 + 2,205.33.
    let leap = grid(&cases, "leap");
    assert!((leap[0][7] - 7_718.66).abs() < 1e-9, "{}", leap[0][7]);
    // 5,000 paid against 8,268.87 of interest: nothing repaid, 14,384.96 short.
    let short = grid(&cases, "shortfall");
    assert_eq!([short[0][8], short[0][10]], [0.0, 100_000.0]);
    assert!((short[0][9] - 14_384.96).abs() < 1e-9, "{}", short[0][9]);
    // 5 repayments in a leap year, 2 of them on one day: 4 balances, 7,547.73.
    let several = grid(&cases, "several");
    assert!((several[0][7] - 7_547.73).abs() < 1e-9, "{}", several[0][7]);
    assert!(
        (several[0][10] - 86_047.73).abs() < 1e-9,
        "{}",
        several[0][10]
    );
    let early = grid(&cases, "early");
    assert_eq!((early.len(), early[0][8], early[0][10]), (1, 50_000.0, 0.0));
    // The final year's minimum is a year's interest on the base and the base itself, to
    // the cent: 32,014.43 x 1.0877 = 34,822.0955, so 34,822.10.
    let last = grid(&cases, "final");
    assert_eq!((last.len(), last[1][3], last[1][10]), (2, 1.0, 0.0));
    // 40,000 overpays: the principal is the 32,014.43 owing, not 37,200.03.
    assert!((last[1][8] - 32_014.43).abs() < 1e-9, "{}", last[1][8]);
    assert!((last[1][5] - 34_822.10).abs() < 1e-9, "{}", last[1][5]);
    assert!((last[1][5] - cent(last[1][4] * 1.0877)).abs() < 1e-9);
    let secured = grid(&cases, "secured");
    assert_eq!((secured.len(), secured[5][0]), (6, 2027.0));
    assert!(
        (secured[0][5] - 27_031.17).abs() < 1e-9,
        "{}",
        secured[0][5]
    );
}

#[test]
fn the_div7a_interest_rounds_each_balance_half_up() {
    let cases = div7a_schedule_cases();
    // 92.085 rounds up; 1,017.42 + 968.14, as 1,017.424999726 is below the half cent;
    // 135.94 + 1,384.34, as 135.935 is an exact half cent.
    assert!((grid(&cases, "tie")[0][7] - 92.09).abs() < 1e-9);
    assert!((grid(&cases, "below_half")[0][7] - 1_985.56).abs() < 1e-9);
    assert!((grid(&cases, "exact_half")[0][7] - 1_520.28).abs() < 1e-9);
    // 3,088,333.305 + 3,095,335.58: an exact half cent above $1 million still rounds up.
    assert!((grid(&cases, "large")[0][7] - 6_183_668.89).abs() < 1e-9);
    assert!((grid(&cases, "final_half")[0][5] - 10_891.19).abs() < 1e-9);
}

#[test]
fn the_cent_rounds_an_exact_half_up_at_any_size() {
    // 338/365 x 8.27% x 77,808,875 is exactly 5,958,795.505; the double is 5,958,795.504999999.
    assert_eq!(cent(338.0 / 365.0 * 0.0827 * 77_808_875.0), 5_958_795.51);
    assert_eq!(cent(5_958_795.505), 5_958_795.51);
    assert_eq!(cent(183.0 / 365.0 * 0.0877 * 23_139.0), 1_017.42);
    assert_eq!(cent(-92.085), -92.09);
    assert_eq!(cent(1e-9), 0.0);
    assert_eq!(cent(1.234_567_890_123e13), 12_345_678_901_230.0);
}

#[test]
fn a_division_7a_cell_must_match_excel_to_the_cent_at_any_size() {
    // `large`'s minimum: a cent off is within `close`'s relative 1e-9 above $10 million.
    let (want, cent_off) = (float(15_409_334.26), float(15_409_334.27));
    let large = "div7a_schedule_large";
    assert!(close(&cent_off, &want));
    assert!(!cell_matches(large, &cent_off, &want));
    assert!(cell_matches(large, &want, &want));
    let rate = float(0.0877);
    assert!(cell_matches(large, &rate, &rate));
    assert!(!cell_matches(large, &rate, &float(0.0878)));
    let message = text("LoanAmount must be 0 or more.");
    assert!(cell_matches(large, &message, &message));
    assert!(!cell_matches(large, &message, &want));
    // Other cases keep `close` alone.
    assert!(cell_matches("other", &cent_off, &want));
}

#[test]
fn the_div7a_payout_year_and_a_loan_repaid_before_lodgment() {
    let cases = div7a_schedule_cases();
    // 2027 pays 33,422.11 against a minimum of 34,822.10 (the base x 1.0877) on a base
    // of 32,014.43 and interest of 1,407.68 to the cent, so it clears the loan on 31
    // December, as the ATO calculator does, with no shortfall; 2026 does have one.
    let payout = grid(&cases, "payout");
    assert_eq!((payout.len(), payout[1][9], payout[1][10]), (2, 0.0, 0.0));
    assert!((payout[1][8] - payout[1][1]).abs() < 1e-9);
    assert!(payout[1][5] > payout[1][6] && payout[0][9] > 0.0);
    // A cent less leaves 0.01 and falls 1,400.00 short of the 34,822.10 minimum.
    let less = grid(&cases, "payout_cent");
    assert_eq!(less.len(), 2);
    assert!((less[1][9] - 1_400.0).abs() < 1e-9 && (less[1][10] - 0.01).abs() < 1e-9);
    // 52,453.67 on 31 January 2026 pays out 50,000 and 2,453.67 of interest: one row.
    let mid = grid(&cases, "payout_mid");
    assert_eq!((mid.len(), mid[0][9], mid[0][10]), (1, 0.0, 0.0));
    // 33,422.106 is used as given: principal 32,014.426, the 0.004 left rounds to 0.00.
    let fraction = grid(&cases, "fraction");
    assert_eq!(
        (fraction.len(), fraction[1][9], fraction[1][10]),
        (2, 0.0, 0.0)
    );
    assert!((fraction[1][8] - 32_014.426).abs() < 1e-9);
    let (_, formula, gone) = cases
        .iter()
        .find(|(id, _, _)| id == "div7a_schedule_gone")
        .expect("the repaid case");
    assert!(
        formula.starts_with("=oz.Div7AScheduleλ(75000.0,2014,7,"),
        "{formula}"
    );
    assert_eq!(gone, &one(text(DIV7A_NO_LOAN)));
}

#[test]
fn every_case_has_a_distinct_id_and_names_an_indexed_function() {
    let index = read("functions.csv");
    let cases = cases();
    let ids: BTreeSet<&str> = cases.iter().map(|(id, _, _)| id.as_str()).collect();
    assert_eq!(cases.len(), ids.len());
    for (id, formula, _) in &cases {
        let (_, after) = formula
            .split_once("oz.")
            .unwrap_or_else(|| panic!("case={id}: no oz. call"));
        let name = after.split('(').next().unwrap_or_default();
        assert!(
            index.contains(&format!("oz.{name},")),
            "case={id}: oz.{name} is not in functions.csv"
        );
    }
}

#[test]
fn the_excel_results_record_the_committed_workbook_and_inputs() {
    let results = load(&read_sig(RESULTS));
    let base = load(&read("release/workbook-base.json"));
    let workbook = field(&results, "workbook_sha256");
    assert_eq!(workbook, field(&base, "sha256"));
    assert_eq!(workbook.as_str(), Some(sha256("ozzit.xlsx").as_str()));
    // Retained by tools/excel_eval_formulas_verified.ps1, which records what it ran.
    for (key, path) in [
        ("cases_sha256", CASES),
        ("helper_sha256", "tools/excel_eval_formulas.ps1"),
        (
            "evidence_helper_sha256",
            "tools/excel_eval_formulas_verified.ps1",
        ),
    ] {
        assert_eq!(
            field(&results, key).as_str(),
            Some(sha256(path).as_str()),
            "{key}"
        );
    }
    let excel = field(&results, "excel").as_str().expect("an Excel version");
    assert!(
        common::matches(r"^\d+\.\d+ build \d+\n?\z", excel),
        "{excel:?}"
    );
}

#[test]
fn excel_returned_every_expected_value() {
    let results = load(&read_sig(RESULTS));
    let Json::Object(returned) = field(&results, "results") else {
        panic!("results is not a mapping")
    };
    let cases = cases();
    let mut names: Vec<&str> = returned.iter().map(|(id, _)| id.as_str()).collect();
    let mut ids: Vec<&str> = cases.iter().map(|(id, _, _)| id.as_str()).collect();
    names.sort_unstable();
    ids.sort_unstable();
    assert_eq!(names, ids);
    for (id, _, expected) in &cases {
        let got = list(field(field(&results, "results"), id));
        let shape = |grid: &[Json]| grid.iter().map(|row| list(row).len()).collect::<Vec<_>>();
        assert_eq!(
            shape(got),
            shape(list(expected)),
            "case={id}: shape differs"
        );
        for (got_row, want_row) in got.iter().zip(list(expected)) {
            for (value, want) in list(got_row).iter().zip(list(want_row)) {
                assert!(
                    cell_matches(id, value, want),
                    "case={id}: got {}, want {}",
                    value.repr(),
                    want.repr()
                );
            }
        }
    }
}

#[test]
fn the_pcg_2021_4_examples_by_hand() {
    let all = pcg_vectors();
    let get = |label: &str| profit_allocation(all.iter().find(|v| v.0 == label).expect(label));
    let percent =
        |x: f64, places: i32| (x * 100.0 * 10f64.powi(places)).round() / 10f64.powi(places);
    // Each score, aggregate, zone and effective tax rate (to 2 places) as the source states
    // them: PCG 2021/4 Tables 4 to 15 and the ATO page's examples.
    for (label, scores, total, zone, rate) in [
        ("case_1", [4, 3], 7, "Green", 31.56),
        ("case_2", [4, 3], 7, "Green", 32.54),
        ("case_3", [3, 4], 7, "Green", 27.18),
        ("case_4", [3, 3], 6, "Green", 33.35),
        ("case_5", [4, 3], 7, "Green", 31.53),
        ("case_8", [4, 3], 7, "Green", 33.32),
        ("case_9", [4, 3], 7, "Green", 30.61),
        ("case_10", [4, 4], 8, "Amber", 28.56),
        ("case_11", [3, 3], 6, "Green", 32.92),
        ("case_12", [4, 3], 7, "Green", 30.11),
        ("brooke", [3, 3], 6, "Green", 30.92),
    ] {
        let (rows, got, name) = get(label);
        assert_eq!(
            (rows.len(), rows[0][3], rows[1][3]),
            (2, f64::from(scores[0]), f64::from(scores[1])),
            "{label}"
        );
        assert_eq!((got, &name[..5]), (total, zone), "{label}");
        assert!((percent(rows[1][2], 2) - rate).abs() < 1e-9, "{label}");
    }
    for (label, scores, total, zone, rate, benchmark) in [
        ("case_7", [4, 3, 3], 10, "Green", 33.32, 103.0),
        ("julie", [5, 3, 3], 11, "Amber", 30.57, 116.9),
        ("ashley", [6, 4, 6], 16, "Red: ", 26.09, 58.8),
    ] {
        let (rows, got, name) = get(label);
        let s: Vec<f64> = rows.iter().map(|r| r[3]).collect();
        assert_eq!(s, scores.map(f64::from).to_vec(), "{label}");
        assert_eq!((got, &name[..5]), (total, zone), "{label}");
        assert!((percent(rows[1][2], 2) - rate).abs() < 1e-9, "{label}");
        let places = if label == "case_7" { 0 } else { 1 };
        assert!(
            (percent(rows[2][2], places) - benchmark).abs() < 1e-9,
            "{label}"
        );
    }
}

#[test]
fn the_pcg_2021_4_examples_and_edges_by_hand() {
    let all = pcg_vectors();
    let get = |label: &str| profit_allocation(all.iter().find(|v| v.0 == label).expect(label));
    let percent =
        |x: f64, places: i32| (x * 100.0 * 10f64.powi(places)).round() / 10f64.powi(places);
    // Case study 6 (para 154) and Chris: factor 1 only; para 81 makes Felix green.
    let (felix, total, zone) = get("case_6");
    assert_eq!(
        (felix[0][3], felix[1][3], total, zone),
        (1.0, 0.0, 1, "Green: low risk")
    );
    assert_eq!((get("chris").0[0][2], get("chris").0[0][3]), (0.5, 4.0));
    // Examples 4 to 6: the tax used and the effective tax rate.
    let (four, ..) = get("example_4");
    assert_eq!((four[1][0], percent(four[1][2], 1)), (366_385.0, 33.3));
    assert_eq!(get("example_5").0[1][0], 238_450.0);
    assert!((percent(get("example_6_ipp_1").0[1][2], 2) - 30.33).abs() < 1e-9);
    let (two, ..) = get("example_6_ipp_2");
    assert_eq!(two[1][0], 88_169.05);
    assert!((percent(two[1][2], 2) - 38.17).abs() < 1e-9);
    // 100,000.10 + 199,999.90 is 30% exactly in cents (the double sum is 299,999.99999999994).
    assert_eq!(get("binary_edge").0[1][3], 3.0);
    assert_eq!(get("remuneration").0[2][2], 2.1);
    assert_eq!(get("whole_with_benchmark").0[2][3], 0.0);
}

#[test]
fn the_pcg_2021_4_band_edges() {
    // Table 1, each edge a cent below, on and a cent above it: scores for factor 1, 2, 3.
    let want = [
        [[2, 2, 1], [3, 3, 2], [4, 4, 3], [5, 4, 4], [6, 6, 5]],
        [[2, 2, 1], [3, 3, 2], [4, 3, 3], [5, 5, 4], [6, 6, 5]],
        [[2, 2, 1], [3, 3, 2], [4, 4, 3], [5, 5, 4], [6, 6, 5]],
    ];
    let all = pcg_vectors();
    for (factor, edges) in PCG_EDGES.iter().enumerate() {
        for (i, &(edge, _)) in edges.iter().enumerate() {
            for (j, tag) in ["below", "at", "above"].iter().enumerate() {
                let label = format!("f{}_{tag}_{edge}", factor + 1);
                let v = all.iter().find(|v| v.0 == label).expect("an edge vector");
                let got = profit_allocation(v).0[factor][3];
                assert_eq!(got, f64::from(want[factor][i][j]), "{label}");
            }
        }
    }
}

#[test]
fn the_division_296_projection_by_hand() {
    // s 960-285(2) examples 1 and 2: $143,000 and $146,000 round down to $140,000 and $145,000.
    assert_eq!(d296_round_down(143_000, 5_000), 140_000);
    assert_eq!(d296_round_down(146_000, 5_000), 145_000);
    // 147.0 / 140.0 = 1.05: $3,150,000 and $10,500,000.
    assert_eq!(d296_factor(147.0, 140.0), 1050);
    assert_eq!(d296_indexed(3_000_000, 150_000, 1050), 3_150_000);
    assert_eq!(d296_indexed(10_000_000, 500_000, 1050), 10_500_000);
    // 209.8 / 200.0 = 1.049: $3,147,000 rounds down to $3,000,000.
    assert_eq!(
        d296_indexed(3_000_000, 150_000, d296_factor(209.8, 200.0)),
        3_000_000
    );
    // 219.9 / 200.0 = 1.0995 exactly, up to 1.100 (s 960-285(6)): $3,300,000. As a double the
    // quotient is 1.09949999999999992..., which binary rounding to 3 places takes to 1.099.
    assert_eq!(d296_factor(219.9, 200.0), 1100);
    assert_eq!(d296_indexed(3_000_000, 150_000, 1100), 3_300_000);
    assert_eq!(d296_indexed(10_000_000, 500_000, 1100), 11_000_000);
    // 139.0 / 140.0 = 0.993: not indexed (s 960-285(4)).
    assert_eq!(d296_factor(139.0, 140.0), 993);
    assert_eq!(d296_indexed(3_000_000, 150_000, 993), 3_000_000);
    // Each year indexes the 2026-27 amount: 1.06 gives $3,150,000, then 1.04 gives $3,000,000.
    assert_eq!(
        d296_indexed(3_000_000, 150_000, d296_factor(148.4, 140.0)),
        3_150_000
    );
    assert_eq!(
        d296_indexed(3_000_000, 150_000, d296_factor(145.6, 140.0)),
        3_000_000
    );
}

#[test]
fn the_division_296_projection_examples_by_hand() {
    let tax = |y: D296Year, base: f64| d296_row(&y, base)[5];
    // EM example 1.1: Jordan, $4m, $100,000 of earnings: 25%, $3,750.
    assert_eq!(
        tax(d296(2027, 100_000.0, 0.0, 4_000_000.0, 0.0), 140.0),
        3_750.0
    );
    // EM example 1.2: Kelly, $12m, $500,000: 75% and 16.67%, $56,250 + $8,335 = $64,585.
    assert_eq!(
        tax(d296(2027, 500_000.0, 0.0, 12_000_000.0, 0.0), 140.0),
        64_585.0
    );
    // EM example 1.3: Kenny, $150,000 then $170,000: nothing.
    assert_eq!(
        tax(d296(2028, 10_000.0, 150_000.0, 170_000.0, 140.0), 140.0),
        0.0
    );
    // $3.5m against $3.15m: 10% of $100,000 at 15% is $1,500.
    assert_eq!(
        tax(
            d296(2028, 100_000.0, 3_500_000.0, 3_200_000.0, 147.0),
            140.0
        ),
        1_500.0
    );
    // The greater balance, $3.5m against $3m: 14.29% of $100,000 at 15% is $2,143.50.
    assert_eq!(
        tax(
            d296(2028, 100_000.0, 3_500_000.0, 2_900_000.0, 140.0),
            140.0
        ),
        2_143.5
    );
    // 1.1: $3.3m and $11m; $12m gives 72.5% and 8.33% of $500,000: $54,375 + $4,165.
    assert_eq!(
        tax(
            d296(2028, 500_000.0, 12_000_000.0, 11_500_000.0, 154.0),
            140.0
        ),
        58_540.0
    );
    // A 2026-27 row agrees with oz.Division296Taxλ's model.
    for (earnings, balance) in [
        (200_000.0, 4_000_000.0),
        (500_000.0, 12_500_000.0),
        (70_000.0, 3_500_000.0),
    ] {
        let got = tax(d296(2027, earnings, 0.0, balance, 0.0), 140.0);
        assert!(
            (got - division_296(earnings, balance)).abs() < 1e-6,
            "{got}"
        );
    }
}

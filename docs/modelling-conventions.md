# Modelling conventions

This page reads Ozzit's design against two public modelling guides: the FAST
Standard, version 02c (July 2019), and the ICAEW Financial Modelling Code (2024).
For each rule that bears on a function library, it records whether Ozzit follows
it, departs from it and why, or finds that it does not apply; a few rules turn on
how a model calls the functions, or have no settled position, and the table says
so. It is a reading of
the rules against the source at the commit that adds this page, not a claim that
Ozzit complies with either guide.

Both guides were written for models: workbooks with inputs, a time axis,
calculations and outputs. Ozzit is a library of 202 LAMBDA functions and 7 help
tables that models call. FAST 02c mentions neither LAMBDA nor dynamic arrays, and
the ICAEW Code does not mention LAMBDA, so each rule is read for its purpose.
Rules about workbook and worksheet layout still apply to any model built with
Ozzit, including the 13-week cash-flow template, which this page does not assess.

## Named LAMBDA functions

The largest question is Ozzit's form. A named LAMBDA hides its arithmetic behind a
name, which FAST 3.03-08 warns against for ranges, and its definition is a
multi-line formula, which FAST 3.03-01 to 3.03-03 rule out in cells. Against that:

- The call is short and names what it returns, and its arguments stay in view:
  `=oz.CashRatioλ(Cash, Liabilities)`.
- The arithmetic is readable outside Name Manager. [`src/`](../src/) holds each
  definition as text, [`oz.txt`](../oz.txt) holds the library as one Advanced
  Formula Environment module, and every function except the three `λDV`
  argument validators returns its own help table (description, parameters and a
  worked example) when called without its required arguments.
- Each definition stages its work in named `LET` steps (defaults, checks,
  procedure, result), which is FAST's calculation-block idea (2.02) inside one
  formula.
- CI checks that the text views match the workbook (`ozzit verify_sources`,
  `ozzit verify_afe`), and the native Excel self-test in
  [RELEASING.md](../RELEASING.md) checks results.

So the definitions depart from FAST 3.03-01 to 3.03-03 and 3.03-08, and the call
sites follow those rules' purpose. The ICAEW Code's "Minimise calculation
complexity" section accepts that some computations are easier to follow when
such hard rules are broken; Ozzit relies on that. A model that calls Ozzit should
still keep its own formulas short and labelled.

## FAST Standard 02c

| Rule | Ozzit | Reason |
|---|---|---|
| Sections 1 and 2: workbook and worksheet design | Does not apply | They govern models. The library workbook holds help and example sheets, not a model. |
| 3.02-01 Consistent formulas along the series | Depends on the calling model | The rule is about a model's rows. A function that returns a whole series, such as a schedule, lets a row hold one formula rather than copies, but a scalar function such as `oz.CashRatioλ` is copied like any formula, and whether those copies are consistent is the calling model's matter. |
| 3.03-01 to 3.03-03 Formula length and multi-line formulas | Departs in definitions | See [Named LAMBDA functions](#named-lambda-functions). |
| 3.03-05 Use flags to limit IF | Not assessed | FAST accepts simple `IF` use and aims this rule at timing tests that a flag can replace. Ozzit uses `IF` in 133 of its functions, mostly to test inputs and set defaults. The count alone does not decide the rule. |
| 3.03-07 Never nest IFs | Departs | At least 22 functions nest one `IF` inside another, mostly to set a default: `IF(ISOMITTED(Rows), 1, IF(Rows = 0, 1, Rows))` in `oz.RangeToDAλ`. Each nest sits in one named `LET` step. |
| 3.03-08 Do not use Excel Names | Departs | Every function is a name; that is how Excel delivers a LAMBDA library. See [Named LAMBDA functions](#named-lambda-functions). |
| 3.03-09 Do not construct array formulas | Departs | The functions return dynamic arrays by design. FAST's exceptions cover a calculation that cannot be done without arrays (3.03-09.2) and one where avoiding arrays is harder to review than the array form (3.03-09.3); a schedule that returns one row of periods from one call rests on the second. |
| 3.04-01 No embedded constants | Departs in part | `oz.GSTAddλ` and `oz.GSTExtractλ` fall back to a rate of 0.1 written into the formula, `IF(ISOMITTED(Rate), 0.1, …)`. A caller can pass a rate and the help gives the source, but the fallback is still a tax rate embedded in a formula: commercial information of the kind FAST says never to embed (its example is an inflation rate), and the kind of hardcoding the ICAEW Code gives as its example. `oz.DayCountRateλ`, `oz.Depreciateλ` and `oz.TimelineOffsetλ` embed 30.5 days a month to turn day counts into whole months; FAST allows universal constants such as 12 months a year, and 30.5 is an approximation, not a universal constant. `oz.DSIλ` defaults its days to 365 and takes `Days` to override it, a stated convention. |
| 3.05 Labelling | Follows in part | Every help table names and describes each parameter and marks it required or optional; not every parameter carries a unit. The three `λDV` validators have no help table. |
| 3.06 Links | Does not apply | The library has no links between cells. |
| 4.01-01 INDEX over CHOOSE | Departs narrowly | Every function ends with `CHOOSE` over values already named in `LET`: the result, the help table or a message, or for the three `λDV` validators TRUE, their messages or an error. The departure is confined to that last step; functions that pick from a series use `INDEX` (39 functions). |
| 4.01-02 Never use NPV | Follows | No function calls `NPV` or `XNPV`. |
| 4.01-03 No OFFSET or INDIRECT | Departs in 3 functions | `oz.RangeToDAλ` and its copies `oz.RangeToDAEλ` and `oz.RangeToDAUλ` use `OFFSET` to return a block of a given size from a starting cell. Their help points to Excel's newer TRIMRANGE and trim references for the same job. No function calls `INDIRECT`. |
| 4.01-04 ROUND | Follows | 24 functions round. Six turn day counts or effective lives into whole months or periods, which a schedule needs, and `oz.Div7AMinRepaymentλ` and `oz.Div7AScheduleλ` round a part-year remaining term up to whole years, as section 109E(6) of the Income Tax Assessment Act 1936 requires. `oz.CPIFactorλ` rounds input CPI index numbers to whole thousandths before dividing to apply exact half-up 3-decimal-place rounding under section 960-275(5) of the Income Tax Assessment Act 1997 without binary floating-point drift. `oz.Allocateλ` rounds each part to the cent and puts the difference in the last part, as its help states: the single, stated adjustment point the rule asks for instead of rounding throughout. `oz.PAYGWithholdingλ` rounds to the dollar at the steps the ATO's Schedule 1 sets, so its amounts match the ATO's. `oz.BonusWithholdingλ` rounds inputs to whole cents before applying Schedule 5 steps, and `oz.BonusPoolλ` allocates whole cents by largest-remainder so the shares sum to the pool exactly. `oz.HPScheduleλ` rounds payments and interest to the cent and puts the difference in the final payment, as its help states. `oz.CGTParcelsλ` rounds each share of a parcel's cost base or a sale's proceeds as the difference of the rounded shares to its ends, so the shares add up to the whole, `oz.NetCapitalGainλ` rounds its inputs to whole cents so its sums stay exact, and `oz.MainResidenceCGTλ` takes `Gain` to whole cents and `PartPct` to hundredths of 1%, rounding taxable capital gain to the cent so taxable and exempt gains add back to `Gain`. `oz.SmallBusinessPoolλ` adds whole dollars and rounds the rest of each amount to its 15 significant digits and at most 15 decimal places, so a pool is exactly 0 or $20,000 when its amounts add to it; it rounds nothing else. `oz.DifferenceCheckλ` rounds a difference to whole cents only to test it for divisibility by 9, and returns its amounts unrounded. `oz.Division296Taxλ` rounds each share of the balance above a threshold to a percentage with 2 decimal places, as sections 296-40 and 296-45 of the Income Tax Assessment Act 1997 require, and returns the tax unrounded; `oz.Division296Projectionλ` does the same, and rounds each indexation factor to 3 decimal places and each indexed threshold down to a multiple of $150,000 or $500,000, as section 960-285 requires. `oz.LumpSumArrearsOffsetλ` works each recent accrual year's rate on its arrears to 3 decimal places, raised by 0.001 when the fourth would be more than 4, as section 159ZRD(2) and (3) of the Income Tax Assessment Act 1936 require, and returns the offset unrounded. `oz.ProfitAllocationλ` takes each amount to whole cents so each band edge of PCG 2021/4 is tested exactly, and returns its measures unrounded. `oz.PSIResultsTestλ` takes each contract amount to whole cents so the 75% threshold of section 87-18 is tested on whole cents without binary residue, and returns its amounts and shares unrounded. |
| 4.02-02 Do not merge cells | Departs | 48 of the workbook's 49 sheets merge a few cells, mostly for titles and notes. Of the 51 formulas in merged ranges, 46 are a title showing the sheet's name, `=TEXTAFTER(CELL("filename",A1),"]")`; the other 5 are examples, such as the help-table call `=oz.Amortiseλ()`. |
| 4.03-01 Fully anchored references in Names | Does not apply | A LAMBDA name refers to no range, so there is nothing to anchor. |
| 4.03-02 Workbook-level Names | Follows | Every function name is workbook-level; the only sheet-level names are Excel's print areas. |
| 4.06 Macros | No settled rule | FAST 02c's position is still being developed. Ozzit ships an ordinary `.xlsx` with no macros. |

## ICAEW Financial Modelling Code (2024)

The Code's text is reserved, so this page quotes its section headings only.

| Section | Ozzit | Reason |
|---|---|---|
| Model definition and purpose; layout and structure | Does not apply | They govern a model's scope, goals, layout and navigation. |
| Include user guidance | Follows | Every function except the three `λDV` validators has a help table, and 7 About tables list each module's functions. |
| Avoid duplication | Departs | Utilities repeats the 17 Essentials functions with a `U` suffix, with its own About table, so that it can be installed alone; see the [function guide](function-guide.md). |
| Don't hide things | Departs, with copies | The logic sits in Name Manager, not on a sheet; `src/`, `oz.txt` and the help tables are the visible copies, and CI checks them against the workbook. |
| Use consistent formulas | Depends on the calling model | As FAST 3.02-01. |
| Use clear and meaningful labels; use clear range names | Follows | Function names say what they return, the `λ` suffix marks a function, and the `oz.` prefix marks the module. |
| Document VBA code clearly (user-defined functions in cells) | Departs | Under this heading the Code advises against user-defined functions in workbook cells. It has VBA in view and does not mention LAMBDA, but read for its purpose, logic a reader cannot see in the cell, it applies: Ozzit's 202 functions exist to be called from cells. The mitigations are those under [Named LAMBDA functions](#named-lambda-functions). |
| Review and test your models | Follows in part | Testing is evidenced: CI runs the verification gates in [CONTRIBUTING.md](../CONTRIBUTING.md), and releases need the native Excel self-test and cached-value evidence in [RELEASING.md](../RELEASING.md), where a maintainer approves each release candidate. No separate review of formula changes is documented. |
| Minimise calculation complexity | Departs in definitions | As FAST 3.03-01 to 3.03-03; the Code allows it where breaking a hard rule is easier to follow. |
| Build traceable references (no array formulas) | Departs | As FAST 3.03-09. |
| Avoid hardcoding | Departs in part | As FAST 3.04-01: the GST functions' 0.1 fallback and the 30.5 days a month are embedded; `oz.DSIλ`'s default of 365 days is a stated convention. |
| Avoid circular references | Follows | No function refers to its own result. |
| Avoid unnecessary rounding | Departs once | `oz.Allocateλ` balances rounded parts back to the original amount, which the Code advises against; its help says so. The other rounding produces whole periods, not presentation. |
| Use VBA and macros sparingly | Follows | No VBA. |

## Sources and credit

- *The FAST Standard*, version 02c (July 2019), FAST Standard Organisation,
  [fast-standard.org](https://www.fast-standard.org), licensed under
  [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). This page cites its
  rule numbers, shortens and paraphrases their titles, and adds Ozzit's own
  verdicts; it does not reproduce the Standard.
- *Financial Modelling Code* (2024), ICAEW, [icaew.com](https://www.icaew.com).
  All rights reserved by ICAEW; the page quotes section headings only and
  reproduces no substantive passage.

Both documents were read on 29 September 2026. The figures above come from
[`src/`](../src/) and `ozzit.xlsx` at the same commit;
`tools/ozzit/tests/repository/modelling_conventions.rs` recomputes each of them and
fails when one changes.

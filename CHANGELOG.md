# Changelog

## v3.17.0, 20 December 2026, fee recovery, main residence CGT and the PSI results test

Published on 30 December 2026. The workbook retains the cover date of 20 December 2026
and now has 202 functions and 7 named help tables (209 named formulas).

### Added

- `oz.RecoveryRateλ(FeesBilled, StandardValue)` divides fees billed by the
  standard value of time recorded for the same jobs and period. Exclude GST
  and disbursements from both amounts. A zero standard value gives `#DIV/0!`.
- `oz.MainResidenceCGTλ(Acquired, Sold, Gain, [MovedIn], [Practicable], [Absences], [PartPct], [PartFrom], [PartTo])`
  computes the main residence CGT exemption and partial day/floor-area apportionment under
  ITAA 1997 Subdivision 118-B (`ss 118-110, 118-135, 118-145, 118-185, 118-190` and
  `118-192`), merging contiguous absences, resetting the 6-year clock on return home,
  flagging `s 118-192` market-value resets and refusing ATO example 72 vs 80 boundary days,
  the 20 August 1996 7.30 pm cutover and `s 118-190(3)` with `#NUM!`.
  `ozzit main_residence_cgt` adds the function and its `AboutFinancialMoreλ` row.
- `oz.PSIResultsTestλ(Amounts, ProducesResult, SuppliesTools, LiableForDefects)` tests the
  75% contract-by-contract personal services income results test under ITAA 1997 s 87-18(1)
  and (3) on whole cents, keeping blank cells, empty text and `'Unknown'` inputs as unknown
  until required facts exist rather than coercing missing facts to `FALSE` or `0`.
  `ozzit psi_results_test` adds the function and its `AboutFinancialMoreλ` row.

## v3.16.0, 20 December 2026, 2027-28 individual income tax

Cut on 20 December 2026 from the changes on `main` since v3.15.1. The library keeps 199
functions across 7 named help tables (206 named formulas).

### Changed

- `oz.IncomeTaxλ` takes `IncomeYear` 2028 (2027-28): residents pay 14% from $18,200 to
  $45,000 under Schedule 7 Part I of the Income Tax Rates Act 1986 as amended by the Treasury
  Laws Amendment (More Cost of Living Relief) Act 2025; foreign residents' rates are unchanged.
  It still leaves out the working Australians tax offset (ITAA 1997 Subdivision 61-E) and extra
  income tax on capital gains (ITAA 1997 Division 119) that start in 2027-28.
- `oz.IndividualTaxTotalλ` takes 2028 for income tax and the 2% Medicare levy. The ATO has not
  published 2027-28 Medicare levy surcharge or study and training loan thresholds, so 2028 refuses
  a resident without full-year hospital cover and any study and training loan repayment rather
  than reuse 2026-27 figures. Results for 2025 to 2027 are unchanged.
- `README.md` leads 'Start with a task' with `oz.IndividualTaxTotalλ` and adds a 5-question FAQ.
- `Cover!A3` advances to 20 December 2026.

## v3.15.1, 19 December 2026, release attestation recovery for 199 functions

Cut on 19 December 2026. Ships the exact 199-function workbook (`ozzit.xlsx` SHA-256
`534164677e7ec24189a745b856b4e9a1d8d150508c0e8c23dbd764d8fd6bbcea`, 706,240 bytes)
across 7 named help tables (206 named formulas) introduced on `main` since v3.14.0.

### Changed

- Supersedes the unpublished signed tag `v3.15.0` (`bce32016da1a16f190767fee14262eaac24e9ca2`),
  which was pushed before `Verify workbook` on `main` completed and was left unpublished per
  `RELEASING.md` rather than moving or reusing the tag.
- Updates `README.md`, `docs/practice-improvements.md`, `.github/assets/banner*.svg` and
  `.github/social-preview.{svg,png,md}` to 199 functions and 206 named formulas.

## v3.15.0, 19 December 2026, CPI inflation, commercial FBT and salary packaging

Cut on 19 December 2026 from the changes on `main` since v3.14.0. It takes the library
from 189 to 199 functions across 7 named help tables (206 named formulas).

### Added

- `oz.CPIFactorλ(CurrentCPI, BaseCPI, [FloorAtOne])` computes the Australian CPI indexation
  factor under ITAA 1997 Subdivision 960-M (ss 960-270(2) and 960-275(1A) and (5)), rounded
  to 3 decimal places half up.
- `oz.RealRateλ(NominalRate, InflationRate)` and `oz.NominalRateλ(RealRate, InflationRate)`
  compute exact Fisher real and nominal rates, unrounded.
- `oz.RealValueλ(Amounts, IndexSeries, [BaseIndex])` deflates a row of nominal amounts to
  constant-dollar real terms using a matching CPI or index series and optional base index,
  unrounded.
- `oz.LeaseEscalationλ(BasePayment, Periods, ReviewEvery, EscalationRates, [Cap], [Collar], [Ratchet])`
  builds an escalated periodic lease payment row stepped every `ReviewEvery` periods by
  `EscalationRates` with optional cap, collar and downward ratchet, unrounded. `ozzit cpi_inflation`
  adds all 5 inflation and escalation functions.
- `oz.FBTLoanλ(DailyBalanceSum, AccruedInterest, StatutoryRate, [FBTYear], [IncomeUse], [AccruedDeduction])`,
  `oz.FBTExpenseλ(Expenditure, Paid, [EmployeeContribution], [IncomeUse], [PortionDeduction])` and
  `oz.FBTDebtWaiverλ(WaivedAmount, [CommercialBadDebt])` compute loan, external expense payment and
  debt waiver fringe benefit taxable values under FBTAA 1986 Divisions 3, 4 and 5 (including the
  otherwise deductible rule, Type 2 gross-up, 47% FBT and RFBA).
- `oz.SalaryPackageλ(Salary, Type2Benefits, [Type1Benefits], [MealEntertainment], [EmployerType], [IncomeYear], [MealsType1], [HasHELP], [PrivateCover], [Resident])`
  compares annual salary packaging outcomes for s 57A FBT-exempt (public benevolent institutions and
  public hospitals) and s 65J rebatable employers, composing `oz.IndividualTaxTotalλ`.
- `oz.NovatedLeaseλ(Salary, CarPrice, GSTCosts, OtherCosts, [ElectricExempt], [IncomeYear], [DaysAvailable], [FBTYear], [ReducedBase], [HasHELP], [PrivateCover], [Resident])`
  compares annual novated car leases under the FBTAA s 8A EV exemption or s 9 employee contribution
  method, composing `oz.FBTCarStatutoryλ` and `oz.IndividualTaxTotalλ`. `ozzit commercial_fbt` adds
  all 5 FBT and salary-packaging functions.

### Changed

- `Cover!A3` advances to 19 December 2026 and 199 functions, and `AGENTS.md`, `RELEASING.md`,
  `docs/function-guide.md`, `docs/modelling-conventions.md` and `docs/workbook-use.md` record
  199 functions, 7 named help tables (206 named formulas) and 4,155 self-test assertions across
  1,129 workbook formulas.

## v3.14.0, 18 December 2026, bonus withholding, individual tax total and super catch-up

Cut on 18 December 2026 from the changes on `main` since v3.13.0. It takes the library
from 185 to 189 functions and from 6 to 7 named help tables.

### Added

- `oz.BonusWithholdingλ(Earnings, Bonus, Coefficients, [Period], [Method], [Periods], [AverageEarnings], [PriorAdditional], [PriorWithheld])`
  applies the ATO's Schedule 5 (Method A or Method B(ii)) PAYG withholding rules for bonuses,
  commissions and back payments, reusing `oz.PAYGWithholdingλ` and the caller's Schedule 1
  coefficient table, and returns regular, bonus and total withholding for the current pay period.
- `oz.BonusPoolλ(Pool, Weights, [Modifiers])` allocates a whole-cent bonus pool across 1D weights
  (with optional elementwise modifiers) using largest-remainder cent reconciliation so allocated
  amounts sum to the pool exactly.
- `oz.IndividualTaxTotalλ(TaxableIncome, IncomeYear, [Resident], [PrivateCover], [HasHELP], [SurchargeIncome], [MLSBase], [Family], [Dependants], [RepaymentIncome])`
  combines `oz.IncomeTaxλ`, the general 2% Medicare levy, Medicare levy surcharge and compulsory
  study and training loan repayment for 2024-25 to 2026-27, unrounded. `ozzit bonus_and_tax_total`
  adds all 3 functions.
- `oz.SuperCatchUpλ(IncomeYear, PriorTSB, Contributions, UnusedCaps)` calculates the superannuation
  5-year carry-forward concessional contributions cap, oldest-first consumption, remaining capacity
  and excess concessional contributions under ITAA 1997 s 291-20(1) to (7) for 2019-20 to 2026-27,
  unrounded. `ozzit super_catch_up` adds it.
- `oz.AboutFinancialMoreλ` holds the second half of the Financial module's function list, keeping
  `oz.AboutFinancialλ` within Excel's 8,192-character defined-name limit.
- `docs/australian-modelling.md` and `tools/excel_selftest.ps1` document and check Xero GST export
  rounding and reversing credits in Excel, bringing the self-test baseline to 4,043 assertions across
  1,129 formulas.
- `.github/workflows/mutation-score.yml` and `.github/mutation-score/` add a manual AFE-decoding
  mutation-testing workflow and publish dated mutation score evidence, and `README.md` adds a
  `deps.rs` dependency status badge.

### Changed

- `Cover!A3` advances to 18 December 2026 and 189 functions, and `AGENTS.md`,
  `docs/function-guide.md`, `docs/modelling-conventions.md` and `docs/workbook-use.md` record
  189 functions and 7 named help tables (196 named formulas).
- `.github/workflows/sonar.yml` and `.sonarcloud.properties` verify measured SonarCloud coverage
  from existing CI reports and classify the desktop Excel self-test runners as test code.
- `tools/ozzit` preserves workbook XML diagnostics with the stricter `roxmltree` parser and
  refreshes locked Rust, fuzz, Ruff and GitHub Actions dependencies whilst updating repository
  review-trigger settings.

## v3.13.0, 12 December 2026, workbook audit upgrades

Cut on 12 December 2026 from the changes on `main` since v3.12.0. The workbook remains at 185 functions and 6 named help tables; this release expands `ozzit audit` and the Ozzit skill and workbook guides.

### Added

- `ozzit audit` recognises `TRIMRANGE` trim references (`.:.`, `.:` and `:.`) across relative, absolute, mixed, sheet-qualified, quoted-sheet, full-row and full-column ranges, preserving trim operators in pattern normalisation whilst bounding graph expansion.
- `ozzit audit` adds conservative formula-trap diagnostics for `*IF`/`*IFS` identifier coercion (distinguishing observed numeric-text collisions from numeric-looking equality criteria), calculated-value arrays passed to `*IF`/`*IFS` range arguments, 3-argument `VLOOKUP`, standalone `_xlfn.SINGLE(TAKE/DROP(...))` on ranges, sheet-scoped `definedName` shadowing of workbook names and What-If Data Table (`<f t="dataTable">`) input and axis dependency hazards.
- `ozzit audit` detects cached formula errors (`t="e"` and Excel 365 `XLRICHVALUE` error structures via `futureMetadata`/`rvb/@i` indirection whilst skipping confirmed non-error rich values), broken defined names (`#REF!` and `#NAME?` outside string literals and structured-reference bracket escapes without flagging `LAMBDA` guards) and manual calculation mode (always flagging `calcMode="manual"`, and flagging `calcMode="autoNoTable"` when What-If Data Tables are present).
- `ozzit audit` parser coverage includes `_xlfn.GROUPBY`, `_xlfn.PIVOTBY` and `_xlfn.REGEX*` formulas.
- `skills/ozzit/SKILL.md`, `docs/workbook-use.md` and `docs/valuation-and-sensitivity.md` document copy-cell versus sheet-copy name shadowing, formula guardrails, Excel Copilot managed OneDrive skills, grounded calculation provenance, untrusted workbook `rules`/`.Rules` sheets and observed eager evaluation in `LET`/`IFS`/`SWITCH`.

## v3.12.0, 5 December 2026, meal entertainment

Cut on 5 December 2026 from the changes on `main` since v3.11.0. It takes the library
from 183 to 185 functions.

### Added

- `oz.FBTMealSplitλ(Expense, ExpenseGST)` applies the 50/50 election to all qualifying meal entertainment, including
  qualifying seminar meals. Half the spending is FBT taxable value (FBTAA s 37BA), half is denied a deduction
  (ITAA 1936 s 51AEA) and half the otherwise available GST credit is lost (GST Act s 69-5).
- `oz.FBTMealActualλ(FBTExpense, FBTGST, OtherExpense, OtherGST)` returns the same 3 amounts under actual cost.
  Enter taxable employee and associate benefits where cost equals taxable value (ITAA 1997 s 32-20). The second
  bucket holds only spending denied a deduction under Division 32, such as ordinary client meals. Account separately
  for independently deductible non-FBT meals. Both functions assume purchased business meals and no employee contributions.
  `ozzit meal_entertainment` adds both functions.

### Changed

- The About table lists 185 functions, and 19 About rows are shorter to stay under the 8,000-character name limit.

### Fixed

- The README's Excel Labs steps downloaded the v3.9.0 `oz.txt`, which lacks the 4 functions v3.10.0 and
  v3.11.0 added, whilst saying it was the v3.11.0 library. They now download the v3.11.0 file, and the
  function count gate checks the download's tag with its name count, so `sync_counts` moves both at a release.

## v3.11.0, 5 December 2026, termination pay

Cut on 5 December 2026 from the changes on `main` since v3.10.0. It takes the library
from 181 to 183 functions.

### Added

- `oz.RedundancyTaxFreeλ(Payment, YearsOfService, IncomeYear, [TaxFreeUsed])` returns the tax-free part of a
  genuine redundancy or early retirement scheme payment, ITAA 1997 s 83-170: the payment, or if
  less the base amount plus the service amount x the whole years of service, from the ATO's
  limits for the income years 2007-08 to 2026-27 (`IncomeYear` 2008 to 2027). For an instalment of one redundancy, `TaxFreeUsed` is the tax-free amount already allowed on earlier instalments; the result is the lesser of the instalment and the year's limit less that amount, never below nil. `ozzit termination_pay` adds it.
- `oz.ETPTaxλ(Taxable, IncomeYear, AtPreservationAge, OtherTaxableIncome, [Excluded], [CapUsed])`
  splits a life benefit employment termination payment's taxable component under s 82-10 into
  the amount within the ETP cap (less `CapUsed`) and, unless excluded, the $180,000
  whole-of-income cap (less other taxable income), and the rest, and returns the most tax at 15% or 30%
  and 45%, before the Medicare levy, for 2024-25 to 2026-27. Years outside the ATO's published
  figures are refused; a `CapUsed` at or above the year's ETP cap means the cap is fully used. The conditions of ss 83-175, 83-180 and 82-130 are the caller's.

### Changed

- The About table lists 183 functions, and 9 About rows are shorter to stay under the 8,000-character name limit.

## v3.10.0, 4 December 2026, fringe benefit tax for cars

Cut on 4 December 2026 from the changes on `main` since v3.9.0. It takes the library
from 179 to 181 functions.

### Added

- `oz.FBTCarStatutoryλ(BaseValue, DaysAvailable, FBTYear, [EmployeeContribution])` returns the
  taxable value of a car fringe benefit by the statutory formula method, FBTAA s 9: the base
  value x 20% x the days the car was used or available for private use / the days in the FBT
  year (365, or 366 when the year ending 31 March contains 29 February), less the employee's
  contribution, unrounded, for the FBT years from 2018, as `oz.FBTGrossUpλ`. `ozzit fbt_car` adds it.
- `oz.FBTCarCostλ(OperatingCost, BusinessUse, [EmployeeContribution])` returns the taxable value
  by the operating cost method, FBTAA s 10: the operating cost x (1 - the business use
  percentage), less the employee's contribution, unrounded. Both refuse a contribution above the
  taxable value before contributions, a day count over the year and a business use outside 0 to 1. The ATO's
  worked examples are in the self-test.

### Changed

- The palette retires ivory: platinum takes its place for text and inputs, and white for the
  header and help bands. The README banners and the social card are drawn in platinum too.
  Styling only: no formula, value or cached result changes.
- The function count gate fails a module table row that names a module `functions.csv` does
  not list, as its comment always said it would.

## v3.9.0, 1 December 2026, 14 new functions for tax, superannuation, valuation and checks

Cut on 1 December 2026 from the changes on `main` since v3.8.0. It takes the library
from 165 to 179 functions and gives the Debt module its own About table.

### Added

- `oz.ProfitAllocationλ(Returned, Entitlement, TaxPaid, [Benchmark], [Remuneration])`
  scores a professional firm profit allocation against PCG 2021/4's risk assessment
  factors (Table 1) and returns the aggregate and the risk zone (Table 2): factors 1 and
  2, or all 3 with a commercial remuneration benchmark, green when the practitioner
  returns the whole entitlement (paragraph 81). The gateways are left to the
  practitioner, as the zone row says. Amounts are taken to the cent and each band edge is
  tested exactly; the measures are unrounded. Every worked example in the Guideline and
  on the ATO's page is a cross-check vector.
- `oz.Division296Projectionλ(TotalSuperEarnings, OpeningBalance, ClosingBalance, IncomeYear, [DecemberCPI], [BaseCPI])`
  returns Division 296 tax for each income year from 2026-27 with the thresholds, reference
  amount and percentages behind it. 2026-27's thresholds are enacted; later years index them
  from the CPI index numbers given (ITAA 1997 s 960-285), labelled as projections, with the
  factor rounded exactly on whole thousandths. The Explanatory Memorandum's examples 1.1 to
  1.3 are cross-check vectors.
- `oz.Div7AScheduleλ(LoanAmount, LoanYear, Term, [Repayments], [LodgmentDay], [Rates])`
  returns a Division 7A complying loan schedule under ITAA 1936 s 109E, one row for each
  income year after the loan year: opening balance, benchmark rate, remaining term, the
  minimum yearly repayment's base and amount, repayments, interest at the benchmark rate
  on the balance from time to time (s 109E(7)), worked on the daily balance over the days
  in the income year as the ATO's Division 7A calculator works it, principal (not above
  the opening balance, the amount of the loan repaid), shortfall
  (none in a year that repays the loan, s 109E(1)(b)) and closing balance, with each
  balance's interest and the minimum rounded half up to the cent as that calculator
  rounds them, as read on 30 November 2026 (s 109E itself prescribes no rounding), and
  with the ATO's benchmark rates for 2022 to 2027 built in. A loan with nothing left at
  the lodgment day returns a message, as s 109E(3) makes no amalgamated loan. `ozzit
  div7a_schedule` adds it.
- `oz.IncomeTestλ(Measure, Components, IncomeYear)` returns one of 7 income test measures for
  2024-25 to 2026-27 from 16 components: income for surcharge purposes (ITAA 1997 s 995-1),
  Division 293 income (s 293-20(1)(a)), rebate income (ITAA 1936 s 6(1)), repayment income
  (HESA s 154-5), adjusted taxable income (Family Assistance Act Sch 3 cl 2), total income
  for the super co-contribution (Co-contribution Act s 8) and the spouse's income for the
  spouse contribution offset (ITAA 1997 s 290-230(2)(c)), unrounded. `ozzit income_tests`
  adds it.
- `oz.LumpSumArrearsOffsetλ(TaxableIncome, IncomeYear, AccrualYears, Arrears, AccrualIncomes,
  [NormalTaxableIncome], [AccrualNormalIncomes])` returns the lump sum payment in arrears tax
  offset (ITAA 1936 ss 159ZR to 159ZRD) for a resident individual's income year of receipt
  from 2012-13 to 2026-27, at each year's resident rates, unrounded. On the facts of the ATO's
  worked example, with an assumed 2016-17 taxable income the ATO does not give, it returns
  $3,518.32, which the ATO rounds to $3,518. `ozzit lump_sum_arrears` adds it.
- `oz.Division296Taxλ(TotalSuperEarnings, TotalSuperBalance, IncomeYear)` returns Division 296
  tax for 2026-27: 15% of taxable superannuation earnings and 10% of the very large
  superannuation balance earnings component (ITAA 1997 ss 296-30 to 296-45, as the Treasury
  Laws Amendment (Building a Stronger and Fairer Super System) Act 2026 inserts them, and the
  Imposition Act 2026, s 5), unrounded. `ozzit division_296` adds it.
- `oz.BalancingAdjustmentλ(TerminationValue, AdjustableValue, [SumOfReductions], [TotalDecline])`
  returns the balancing adjustment amount on a depreciating asset under ITAA 1997 s 40-285,
  positive when assessable and negative when deductible, reduced for non-taxable use by sum
  of reductions over total decline under s 40-290(2), unrounded. `ozzit balancing_adjustment`
  adds it.
- `oz.AgeDebtorsλ(Amounts, DueDates, AsAt, [Debtors], [Days])` ages amounts owed into
  Current and overdue-day buckets (1-30, 31-60, 61-90 and over 90 days unless `Days` sets
  other limits), with a row for each debtor when debtors are given and a Total row.
  `oz.DifferenceCheckλ(Difference, [Amounts], [Tolerance])` tests an out-of-balance
  difference for its usual causes: divisible by 9 in whole cents, half the difference, and
  amounts equal to the difference or its half. `ozzit ageing_difference` adds them.
  [Workbook use](docs/workbook-use.md#age-debtors-and-test-a-difference) gives examples.
- Each function's inline help now links to the page that documents it; 19 linked to the
  repository's front page.
- `oz.FCFFBridgeλ(EBIT, TaxRate, Depreciation, CapitalExpenditure, WorkingCapitalChange)`
  returns free cash flow to the firm for each period as 7 rows, from EBIT to FCFF;
  `oz.WACCλ(EquityValue, DebtValue, RiskFreeRate, Beta, EquityRiskPremium, CostOfDebt, TaxRate)`
  the weighted average cost of capital with a CAPM cost of equity; and
  `oz.SensitivityGridλ(Calculation, RowValues, ColumnValues)` a two-way sensitivity grid from a
  `LAMBDA`, without a Data Table. All unrounded. `ozzit valuation_sensitivity` adds them.
  [The page](docs/valuation-and-sensitivity.md) gives their sources.
- `oz.CheckRollUpλ(Checks, [Labels], [Tolerance])` rolls a model's check cells up into one
  status for a banner: OK with the number checked, or FAIL with the number failing and the
  first failing label. TRUE passes, a difference passes within the tolerance, and FALSE, an
  error or text fails. Utilities has the same function as `oz.CheckRollUpUλ`.
  `ozzit check_rollup` adds both.
  [Workbook use](docs/workbook-use.md#roll-checks-up-into-one-status) gives a banner recipe.
- `ozzit audit` also reports a defined name for a range or constant that no formula
  uses, a check row that no other formula reads, a number or formula between a `SUM`
  range and its total that the total leaves out, formula cells that read one another,
  and iterative calculation being on.
  [Workbook use](docs/workbook-use.md#audit-a-workbook) gives the rules.
- [Workbook use](docs/workbook-use.md) shows how a script or agent on Windows looks up a
  function with `ozzit function_reference` and gets Excel's own result for a formula with the
  existing read-only evaluator, and the Ozzit skill points to it.
- `oz.AboutDebtλ` lists the Debt module's 5 functions, which `oz.AboutFinancialλ` listed
  under DEBT MODULE until now, so each of the 6 modules has its own About table.

### Fixed

- Ten About rows in `oz.AboutFinancialλ` lose filler words and the Start sheet's note names
  only `docs/practice-improvements.md`; the companion guide moved there from
  `docs/between-spreadsheets.md`, which is removed.
- `oz.LumpSumArrearsOffsetλ` refuses a `NormalTaxableIncome` above `TaxableIncome`, or an
  `AccrualNormalIncomes` figure above that year's `AccrualIncomes`, with a message: normal
  taxable income only leaves amounts out (ITAA 1936 s 159ZR(1)).
- `oz.AboutFinancialλ` stored 8,133 characters and `oz.Depreciateλ` 8,180, so a few more
  words in either would have passed Excel's limit of 8,192 for a defined name and left a
  workbook Excel refuses to open. With the Debt rows moved to `oz.AboutDebtλ` and shorter
  internal names in `oz.Depreciateλ`, they now store 7,765 and 7,574. `oz.Depreciateλ`'s
  parameters and results are unchanged; its help changes only its VERSION date. `compile_sources` and `verify_workbook` now refuse any name
  over 8,000 characters, and `verify_counts` checks the function guide's module table.

- `ozzit audit` reads a Mac volume-colon link target, such as `Macintosh HD:Users:a.xlsx`,
  as a Mac path instead of a path relative to the workbook, so a target that exists on the
  Mac is no longer reported missing.
- The self-test's error-rate cases for `oz.IndexFactorλ` and `oz.BulletLoanλ` now pass a
  row whose second rate is an error and check that the first period still calculates.
  `HSTACK(0.1, NA())` gave a single `#N/A`, so they had tested a scalar error.
- The 13-week cash-flow template no longer has a circular reference: the formula-error count
  on `Checks & Sources` leaves out `Dashboard!I7`, which shows the checks' own status. Its 2
  unused names, `CashFlowScenario` and `CashFlowSelectedScenario`, are gone. A test runs
  `ozzit audit` over the shipped workbooks.

### Changed

- The cross-checks compare `oz.Div7AScheduleλ`'s cells in cents: the relative tolerance
  they used let a cent through above $10 million. A test comment no longer names a
  third-party calculator.
- The practice-calculators workbook builder is ported to Rust, the unused pyunicode
  generator is removed and `codecov/patch` fails below 100%.

## v3.8.0, 24 November 2026, 14 new functions, Apache-2.0 licence and workbook tooling

Cut on 24 November 2026 from the changes on `main` since v3.7.0. It takes the library
from 151 to 165 functions, moves Ryan Duguid's original work to Apache-2.0 and adds
the native `workbook_source` and `audit` commands.

### Added

- The native `workbook_source` command rebuilds the tracked workbook from the formula modules and a text layout. CI compares every byte and the release digest. A cross-platform Excel check exercises 4 dynamic-array cases. Windows results are recorded in the [compatibility guide](docs/workbook-use.md#check-recalculation-on-windows-mac-or-the-web).

- `oz.LeaseJournalλ(LeaseSchedule, ROUSchedule, [Accounts])` turns the rows of
  `oz.LeaseScheduleλ` and `oz.ROUScheduleλ` into journal lines (period, account, debit,
  credit, narration): the right-of-use asset and lease liability at commencement, then
  each period's interest, payment and depreciation, citing AASB 16 paragraphs 22 to 26,
  31, 32, 36 to 38 and 49 of compilation no. 8. Account names are a parameter.
- `oz.HPScheduleλ(Financed, AnnualRate, Periods, [PeriodsPerYear], [InAdvance], [Balloon])`
  schedules a hire purchase or chattel mortgage in cents, in arrears or in advance, with a
  balloon: the payment is `oz.LevelPaymentλ` at `oz.PeriodRateλ`'s rate, and the final
  payment takes the rounding so the schedule closes on the balloon.
  `oz.HPJournalλ(HPSchedule, [Accounts])` journals it. Neither computes the tax treatment
  (Division 240 of the Income Tax Assessment Act 1997) or GST input tax credits.
- `oz.FinanceCompareλ(CashFlows, DiscountRate, [PeriodsPerYear], [Labels])` returns the
  undiscounted total and the pre-tax present value of each option's cash flows, such as a
  lease, a hire purchase, a loan or a cash purchase, and recommends nothing.
  `ozzit finance_journals` adds the 4 functions to `src/`, the workbook and
  `functions.csv`.
- `oz.CGTParcelsλ(Parcels, Sales)` matches sales of shares or units to parcels first in,
  first out, and returns each match's proceeds, cost base, capital gain or loss and
  whether the parcel was held 12 months, counting neither day (ITAA 1997 s 115-25(1)).
  `oz.NetCapitalGainλ(IncomeYear, Gains, [Discountable], [Losses], [PriorLosses], [Entity])`
  applies the year's and earlier years' capital losses, then the CGT discount, under
  s 102-5(1) for 2025-26 and 2026-27. Both refuse what the Treasury Laws Amendment (Tax
  Reform No. 1) Act 2026 changes from 1 July 2027. `ozzit cgt_parcels` adds the 2
  functions to `src/`, the workbook and `functions.csv`.
- `oz.IncomeTaxλ(TaxableIncome, IncomeYear, [Resident])` returns tax on taxable income at
  the general rates of the Income Tax Rates Act 1986, Schedule 7, for a resident or a
  foreign resident for the whole of 2024-25, 2025-26 or 2026-27, and refuses other years.
  It leaves out the Medicare levy, offsets and special rates. `ozzit income_tax` adds it.
- `oz.Div7AMinRepaymentλ(OpeningBalance, BenchmarkRate, RemainingTerm)` returns the
  minimum yearly repayment of a Division 7A amalgamated loan under ITAA 1936 s 109E(6),
  unrounded, rounding a part-year remaining term up and refusing one over 25 years. The
  benchmark rate is supplied. `ozzit div7a_min_repayment` adds it.
- `oz.MarginSchemeGSTλ(Consideration, MarginBase)` returns the GST on a sale of real property
  under the margin scheme, 1/11 of the amount by which the consideration exceeds the margin
  base (GST Act s 75-10), nil when it does not, unrounded. `ozzit margin_scheme_gst` adds it.
- `oz.FBTGrossUpλ(TaxableValues, Type)` grosses up type 1 or type 2 taxable values with the
  FBTAA s 5B factors at the 47% FBT rate and 10% GST rate, unrounded. It does not value a
  benefit. `ozzit fbt_gross_up` adds it.
- `oz.LowValuePoolλ(OpeningBalance, LowCostAssets, [LowValueAssets], [TerminationValues])` and
  `oz.SmallBusinessPoolλ(OpeningBalance, Additions, [CostAdditions], [TerminationValues])` roll a
  low-value pool (ITAA 1997 s 40-440 and s 40-445) and a general small business pool (Subdivision
  328-D, with the $20,000 low pool value) forward, a year in each column, returning opening,
  deduction, closing and assessable rows, unrounded. `ozzit depreciation_pools` adds them.
- `oz.IndexFactorλ(Rates, [Periods])` returns the cumulative index factor for each period, and
  `oz.BulletLoanλ(Principal, Rates, [CashInterest])` a bullet loan schedule with interest paid in
  cash, capitalised (payment in kind) or split, both unrounded. `ozzit index_factor_bullet_loan`
  adds them. [The page](docs/index-factor-and-bullet-loan.md) describes both.
- `ozzit audit [workbook]` reviews any workbook without changing it and lists a plain number
  sitting between 2 formula cells of one pattern in a row or column (a likely hard-coded
  override), an external link whose file does not exist, that Excel marked missing or that is
  remote and not checked, and each hidden or very hidden sheet and hidden defined name.

### Fixed

- `oz.HPScheduleλ` now limits whole-cent tolerance to binary rounding at the
  size of the financed amount or balloon. It refuses genuine fractions of a
  cent such as 257,446.20001. Valid cent amounts produce the same schedule.

### Changed

- Relicensed Ryan Duguid's original work under Apache-2.0. Earlier releases keep their original terms.

## v3.7.0, 18 November 2026, PAYG withholding and the v3.6.0 known issues fixed

Cut on 18 November 2026 from the changes on `main` since v3.6.0. It takes the library
from 150 to 151 functions. v3.6.0 still behaves as it did, including its 3 known issues,
which the fixes below resolve.

### Added

- `oz.PAYGWithholdingλ(Earnings, Coefficients, [Period])` returns the amount to withhold
  from a weekly, fortnightly, monthly or quarterly payment under the ATO's Schedule 1
  formulas (NAT 1004, for payments from 1 July 2026): weekly earnings in whole dollars
  plus 99 cents, `a * x - b` from the caller's coefficient table, rounded to the nearest
  dollar, and the schedule's conversions to and from the weekly amount. The native
  self-test checks it against every row of the ATO's withholding amounts sample data for
  scales 1, 2, 3, 5 and 6 and the ATO's worked examples. It does not choose the scale,
  apply tax offsets or the Medicare levy adjustment, or do scale 4. A payment more than
  a thousandth of a cent off a whole cent or of 10,000,000,000 or more, or a table whose
  bounds do not rise (only the last row may repeat the bound above it), returns a message. `ozzit payg_withholding`
  adds it to `src/`, the workbook and `functions.csv`.

### Fixed

- `oz.CorkScrewReversalλ` returned #REF! instead of a message when ReversalFlags was
  narrower than Flow1, left out the extra flags of a wider row and used only the first
  row of flags several rows deep. It now returns 'ReversalFlags needs one row with one
  flag for each column of Flow1.' for each.
- `oz.txt` no longer ends 4 comment lines in `oz.IntOnIntλ` and `oz.IRRλ` with a tab,
  which the Advanced Formula Environment does not allow in a module, and
  `ozzit build_module` now refuses a module that contains one.
- `oz.CorkScrewReversalλ` totalled its flows with SUM, as `oz.Corkscrewλ` did before
  v3.6.0, and checked neither Opening nor flows, so a flow typed as text was left out
  of the closing balance. It now takes
  `oz.Corkscrewλ`'s checks and messages: a flow that is text, TRUE or FALSE, and an
  Opening that is not a single number or blank cell, return a message, and an Opening
  of empty text counts as nil. Numbers and blank cells give the same result as before.
  Empty text in a flow is nil, and an error still shows.
- `oz.CorkscrewλDV` refused a blank or empty-text Opening and blank or empty-text flow
  cells, which `oz.Corkscrewλ` accepts as nil, and returned an error for an Opening of
  several cells, which `oz.Corkscrewλ` refuses. It now refuses the same values and
  shapes as `oz.Corkscrewλ`, and its messages say a blank cell is allowed. It still
  names an argument that holds an error, which `oz.Corkscrewλ` lets through when nothing
  else is wrong, so the error shows.

## v3.6.0, 14 November 2026, variance, financial-year periods, level payments and an attribution licence

Cut on 14 November 2026 from the changes on `main` since v3.5.0. v3.5.0 still behaves as
it did, including the defects fixed here. The defects that remain are listed under
[Known issues](#known-issues).

**Licence:** v3.6.0 is the first release under the
[Ryan Duguid Public Attribution Licence 1.0](https://github.com/ryanduguid/Ozzit/blob/v3.6.0/LICENSE); v3.5.0 stays under Apache-2.0,
and v3.4.2 and earlier releases under MIT. See Changed below.

### Added

#### Variance and financial-year periods

Five functions take the library from 143 to 148.

- `oz.Varianceλ(Actual, Budget, [Type])` returns actual less budget, multiplied by
  Type: 1 for income, where an actual above budget is favourable, and -1 for an
  expense recorded as a positive cost. A favourable variance is positive on every
  line; a ledger that stores expenses as negative balances needs both amounts negated
  first. Actual and Budget must be the same shape and hold numbers or blank cells,
  which count as 0. Type may be one value, one for each row, or one for each cell; a
  single blank Type means income. Text or logical amounts, other shapes, and a blank,
  text, TRUE or other value inside a column of Types return a message rather than a
  number; an error in an amount shows.
- `oz.VariancePctλ(Actual, Budget, [Type])` divides that variance by the budget's
  absolute value, so the percentage keeps the variance's sign when the budget is
  negative, as a work in progress movement or a loss can be. Its inputs follow the
  same rules. A zero budget returns #DIV/0!.
- `oz.YearToDateλ(Values, Dates, AsAt, [StartMonth])` totals each row of Values over
  the columns dated from the first day of AsAt's financial year to AsAt, ignoring any
  time of day. A part period counts in full. Dates must be one numeric row matching
  Values' columns, AsAt one date and Values numbers or blank cells; otherwise it
  returns a message, and an error in any column shows. A financial year that would
  start before 1 January 1900 returns #NUM!.
- `oz.FinancialMonthλ(Dates, [StartMonth])` and `oz.FinancialQuarterλ(Dates,
  [StartMonth])` number a date's month (1 to 12) and quarter (1 to 4) within its
  financial year, July being month 1 by default. A StartMonth that is not one whole
  number from 1 to 12, including a range of them, returns a message, as it does in
  `oz.YearToDateλ`.

They reach the workbook through `ozzit variance_fy_periods`, which writes
`src/Dates.txt`, `src/Financial.txt`, their About tables, the defined names and
`functions.csv` at once, as the earlier function passes did. The cover label moves to
148 functions.

#### Level payment and average-balance corkscrew

Two functions take the library from 148 to 150. [The derivations](docs/level-payment-and-corkscrew-rate.md)
are written out with the checks behind them.

- `oz.LevelPaymentλ(Principal, Rates, [Balloon])` returns the level payment at the end
  of each period that leaves Balloon, 0 by default, after the last payment, where each
  period has its own rate. Pass `oz.DayCountRateλ()` as Rates to repay a loan under
  actual day counts, which until now fed only the sculpting functions. With one rate in
  every period it equals `-PMT(rate, periods, Principal, -Balloon)`. Principal and
  Balloon must be single numbers and Rates one row of numbers above -1; anything else
  returns a message.
- `oz.CorkscrewRateλ(Opening, Rates, Flow1, [Flow2], [Flow3], [Flow4])` is a corkscrew
  whose interest is its rate times the average of the period's opening and closing
  balances, added to the closing balance. Each period is solved in closed form, so the
  circular reference a worksheet would need is gone. Rates is one rate for every period
  or one for each; a rate must be a number above -1 and below 2, Opening a single number
  and every flow a number or blank, or the result is a message. A flow typed as text
  would otherwise show in the flows row but be left out of the closing balance.

They reach the workbook through `ozzit level_payment_corkscrew_rate`, under a new LOANS
heading in the Financial About table. The cover label moves to 150 functions.

#### Install routes and a function reference

- The repository is a Claude Code plugin marketplace whose `ozzit` plugin installs
  [the Ozzit skill](skills/ozzit/SKILL.md):
  `claude plugin marketplace add ryanduguid/Ozzit`, then
  `claude plugin install ozzit@ozzit`. The marketplace follows `main`, so supply the
  approved bundle revision. Its manifests pass `claude plugin validate`; installing it
  from GitHub has not been tested.
- The README gives 3 more routes, none tested end to end: upload the zipped
  `skills/ozzit` folder as a Skill for Claude for Excel, give `SKILL.md` to Copilot in
  Excel's skill builder, or import `oz.txt` as one module from its URL at the `v3.5.0`
  tag in the Advanced Formula Environment (see [Known issues](#known-issues)). A table
  on its first screen states that only Windows desktop Excel has been tested.
- `ozzit function_reference <src dir> <functions.csv> <output.json>` writes each
  function's own help, its signature, description, parameters, notes and worked
  examples, as one JSON file joined to `functions.csv`, so a website or an agent can
  document every function from the source. It fails when a name is missing from either
  side, listed twice or filed under another module, or when a help signature differs
  from the index other than in spacing.

### Changed

- Relicensed from Apache-2.0 to the Ryan Duguid Public Attribution Licence,
  Version 1.0: FSL-1.1-ALv2 (Functional Source License, with Apache-2.0 as the
  future licence) plus a public attribution condition. Released versions keep
  their licence.
- `oz.DSIλ(AverageInventory, CostOfGoodsSold, [Days])` takes the days the cost of goods
  sold covers, 365 when omitted or blank, as `oz.ReceivableDaysλ` and `oz.PayableDaysλ`
  already did. It used to fix 365, so a leap year or a quarter needed the cost of goods
  sold scaled first. Days of 0 or less returns #NUM!, and Days that is not a number,
  numeric text included, returns #VALUE!. Existing two-argument calls give the same
  result.
- Every function help table now has a WEBPAGE and a VERSION row. 17 had no VERSION, 4 had
  no link, and 10 labelled the link WEBSITE. A copied function carries only its own
  help, so this is where a reader sees which version it came from. Added VERSION rows
  read 24 October 2026, the date the row was added.
  `tools/ozzit/tests/repository/help_fields.rs` now fails when a help table lacks
  either row.

### Fixed

- `oz.Cumulativeλ` given a block of several rows and columns ran its total through
  the block row by row, so each row opened on the previous row's closing total. It now
  returns a message. A row or a column behaves as before.
- `oz.RollingSumλ`, `oz.RollingAvgλ`, `oz.RollingMaxλ` and `oz.RollingMinλ` window
  over the columns of one row. A column came back as one figure for the whole column,
  and a block as its rows added together. Both now return a message, which suggests
  TRANSPOSE for a column.
- `oz.Depreciateλ` read a SalvageValues entry that is text, such as TBA, or an error
  as 0, so the asset depreciated to nil without warning, and read date text such as
  1/1/2026 as a date serial. Any text or error now returns a message, as numeric text
  already does in `oz.Varianceλ`; passing the error through would have made the whole
  schedule one #VALUE!. A blank cell is still 0. Numeric text such as "100", which
  was read as the number, is now refused too.
- `oz.SumPeriodsλ` help now states what the function already did: a date before the
  first period start is left out of every period, and a date on or after the last
  start goes to the last period. The arithmetic is unchanged.
- `oz.CorkScrewReversalλ` multiplied the balance by its flag, so a ReversalFlags value
  of 2 reversed the opening balance twice over and the period closed on minus it, and
  TRUE or a 1 typed as text passed as 1. Any flag other than 1, 0 or blank now returns
  a message. Rows of ones and blanks or zeros give the same result as before.
- `oz.Corkscrewλ` totalled each period with SUM, which leaves text and TRUE out, so a
  flow typed as text, such as "100", showed in the flows row but never reached the
  closing balance. Opening was not checked: TRUE or "100" passed as a number, and a
  range of several cells returned an error. A flow that is text, TRUE or FALSE, and an
  Opening that is not a single number or blank cell, now return a message, as
  `oz.CorkscrewRateλ` does. Numbers, blank cells and empty text in a flow give the
  same result as before; an Opening of empty text now counts as nil instead of
  returning #VALUE!, and an error still shows.
- `oz.Depreciateλ` help now says that its Revenue from Sale row is the salvage value,
  shown in the disposal period, not sale proceeds, and that DV and PC make it 0. The
  arithmetic is unchanged.
- `oz.Depreciateλ` and `oz.CorkScrewReversalλ` help had no worked example, though
  every other function's help has one. Both now end with one, which the native
  self-test checks. To stay under Excel's 8,192-character limit for a defined name
  and fit above the settings on its worksheet, `oz.Depreciateλ` help puts its method
  codes on 3 rows and each LifeInYears and Timeline note on one row, with the same
  meaning. The arithmetic is unchanged. A test now fails when a demonstration sheet's
  help has no room to spill; `ozzit verify_help_spills` skipped such a cell.
- The Debt module's 5 functions, `oz.AmortiseBλ`, `oz.DebtSculptFixedλ`,
  `oz.DebtSculptVariableλ`, `oz.DebtSculptVariableLRVλ` and `oz.InterestLRVλ`, were
  in no About table. `oz.AboutFinancialλ` now lists them under DEBT MODULE, and a test
  fails when a function is missing from every About table.
- 100 function help tables gave the repository's front page as their WEBPAGE. 81 now
  link the page that explains the function: its own document, the Australian
  modelling, comparison or workbook-use page, or the function guide's worksheet
  catalogue, which also describes the Utilities copies and each Debt function. The
  other 19 have no page of their own and keep the front page. `oz.Depreciateλ`
  NOTES said to see the webpage for how the methods differ from Excel's; it now says
  that DB and DDB differ in the final year and points to their help. A test fails
  when a WEBPAGE inside the repository names no file on `main`.
- 29 functions' formulas changed after the date their VERSION row gave, so a copied
  function could not be told from an older copy: `oz.Amortiseλ` gained
  `FinalPeriodEnd` on 29 September 2026 and still read 20 Aug 2026. Each VERSION now
  gives the date of the last commit that changed its formula, from the Git history
  of `src/`. `tools/ozzit/tests/repository/help_fields.rs` now fails when a formula
  differs from its base (a pull request's base, or for a push to `main` the commit
  `main` held before it) and its VERSION is neither later nor within a day of
  today. Comments, spacing outside literals and the help block are not the formula,
  so a help-only edit keeps its VERSION; any other text, such as a message and its
  spacing, is.
- The practice companion's Benefit totals sheet prefills the 47% FBT rate and the
  2.0802 and 1.8868 gross-up factors under a note that called them illustrative and
  named no period. The note now names the FBT years they apply to, ending 31 March 2023
  to 31 March 2027, as the ATO publishes them. The values are unchanged.

The native self-test gains range-input and shape checks. Each date function is given
worksheet ranges and must match the same dates passed as calculated arrays, because
EDATE and EOMONTH reject a multi-cell range they accept once calculated. The changed
functions are tested on rows, columns and blocks.

`tools/excel_eval_formulas.ps1` now waits for Excel to finish calculating and records a
result only once 2 reads in a row match exactly, failing after 10 reads: one cross-check
run had recorded a blank for a formula that returns text. It also registers a COM
message filter, so a call that a busy Excel rejects is retried for up to 60 seconds,
and reads HasFormula and HasSpill again until they come back true or false.
Rejected calls had failed 4 of 6 runs on an unchanged workbook: 2 threw
RPC_E_CALL_REJECTED and 2 read HasFormula as blank for a formula cell.

`tools/dump_values.ps1` now registers the same filter and reads each sheet's position,
shape and values from one range, again until they agree, and fails if they never do.
`ozzit verify_cache` had failed
1 of 3 runs on an unchanged workbook with an invalid cell position, on the line that
holds the first cell of a sheet, where a blank read would write a position of 0.

`tools/dump_values.ps1`, `tools/refresh_cache.ps1` and `tools/excel_selftest.ps1` now
release every Excel object they hold and wait up to 30 seconds after Quit() for the
Excel process they started, found from its window rather than by name, then end that
process if it is still running. One `ozzit verify_cache` run had left a windowless
Excel behind, and the native gates after it refused to start. The self-test's
YearToDate case for an error in an earlier column built its input with
`HSTACK(NA(), 20)`, which Excel turns into a single #N/A, so the function never
received a column with an error in it; it now passes `{#N/A,20}`.

### Known issues

- `oz.CorkScrewReversalλ` still totals each period's flows with SUM, as `oz.Corkscrewλ`
  did before the fix above, so a flow typed as text, such as "100", or TRUE shows in the
  flows row but is left out of the closing balance. Opening is not checked either.
  Enter every flow as a number or leave the cell blank.
- `oz.CorkscrewλDV`, which checks `oz.Corkscrewλ`'s arguments, refuses a blank Opening,
  blank flow cells and empty text in a flow, all of which `oz.Corkscrewλ` accepts as
  nil. Its message that Opening or a flow must contain only numeric values can therefore
  flag a corkscrew that calculates correctly.
- `oz.txt` ends 4 comment lines with a tab, in `oz.IntOnIntλ` and `oz.IRRλ`. Microsoft's
  module import page says the Advanced Formula Environment allows no tab characters in a
  module and imports only from a GitHub gist URL. Importing `oz.txt` has not been tested;
  the workbook is unaffected.

## v3.5.0, 19 October 2026, ATO benchmark ratios, a dated rate lookup and Apache-2.0

Cut on 19 October 2026 from the changes on `main` since v3.4.2, and published the same
day from the signed tag `v3.5.0`. v3.4.2 still behaves as it did, including the defects
fixed here.

**Licence:** v3.5.0 is the first release under the Apache License 2.0, with a
`NOTICE` file; v3.4.2 and earlier releases stay under MIT. See
[Licence changed to Apache-2.0](#licence-changed-to-apache-20) below.

**New templates:** `templates/practice-calculators.xlsx` and
`templates/retention-reconciliation.xlsx` join `templates/13-week-cash-flow-forecast.xlsx`.

### Added

#### ATO benchmark ratios and a dated rate lookup

Six functions take the library from 137 to 143. `oz.ATOTurnoverλ`,
`oz.ATOBenchmarkRatioλ`, `oz.ATOTotalExpensesRatioλ`, `oz.ATOCostOfSalesRatioλ` and
`oz.ATOLabourRatioλ` restate the ATO's tax return small business benchmark ratios,
re-derived from its "How we calculate benchmark ratios" page (last updated 16 March
2026, read 19 October 2026): turnover falls back to total business income when other
sales are nil or under half of it, total expenses exclude payments to associated
persons, cost of sales excludes salary and wages the return includes in it, and labour
uses W1 where it exceeds the return's salary and wages. They return fractions, as every
Ozzit ratio does, take amounts rather than return labels and ship no benchmark ranges.
`docs/ratio-definitions.md` records where `oz.OperatingRatioλ` and `oz.GrossMarginλ`
differ. The activity statement ratios are left out because the ATO stopped producing
them from 1 July 2017.

`oz.RateAtDateλ` returns the rate in effect on each date from a table of effective dates
and rates the user supplies. It returns a message for a table with a gap, unsorted dates
or a repeated date, and `#N/A` for a date before the first effective date. No rate
table ships, so the library still carries no rate card.

`tools/postbuild/ato_benchmarks_rate_lookup.py` adds all six to every store at once.
Thirty-two native assertions cover their edges, and `tools/tests/test_cross_checks.py`
adds 50 synthetic cross-checks for the lease, loan, benchmark and rate functions whose
expected values are computed independently in Python and matched by a retained native
run. Excel 16.0 build 20527 on 19 October 2026: 1,129 formulas recalculated with 0 in
error, 1,065 assertions with 0 failures and 19,446 cached values equal to what their
formulas produce, with the workbook byte-identical before and after both gates.

#### Four working-capital functions added

Four LAMBDA functions join the Ratios group, taking the library from 133 to 137
LAMBDAs (138 to 142 named formulas, including 5 help tables). They fill the gaps
`docs/ratio-definitions.md` recorded. No worksheet was added; the Ratios About table
lists them under Efficiency Ratios.

- `oz.ReceivableDaysλ(Receivables, Sales, [Days])`: receivable days, or days sales
  outstanding, as receivables divided by sales, multiplied by Days. Days is the number
  of days the sales figure covers and defaults to 365, so one function gives a year's
  figure, a month's, or a rolling three months'.
- `oz.PayableDaysλ(Payables, Purchases, [Days])`: payable days on the same pattern.
  Credit purchases are the matching flow; cost of sales is the common substitute.
- `oz.WIPDaysλ(WIP, RelatedFlow, [Days])`: work in progress days, with WIP and its
  flow on one valuation basis: fee revenue with WIP at charge-out value, or cost of
  sales with WIP at cost.
- `oz.CashConversionCycleλ(InventoryDays, ReceivableDays, PayableDays, [WIPDays])`:
  inventory days plus WIP days plus receivable days, less payable days. Pass WIP days
  only where WIP is not already in the inventory behind the inventory days.

A zero flow returns `#DIV/0!`, as every ratio does, and Days of 0 or less returns
`#NUM!`. A blank Days or WIPDays cell, or an empty string, takes the default for its
own row; any other Days that is not a number, numeric text such as "0" included,
returns `#VALUE!`. None of the four adjusts for GST, so put each balance and its flow
on the same basis first. Twenty native assertions cover those edges, rows of inputs
and the cycle composed from `oz.DSIλ` and the new functions. With the 9 generated
assertions their help adds, all 1,033 assertions pass and all 19,446 cached values
match in Excel 16.0 build 20430 on 29 September 2026.

#### Practice calculator companion

Added `templates/practice-calculators.xlsx` with twenty-one standalone arithmetic
workflows: allocation, contractor revenue, vendor finance, mixed-use loans,
rental summaries, salary packaging, amortisation, timelines, deed reminders and
expiring capacity, loan-offer comparisons, break-even modelling and working-capital
cash release. The companion uses the current Mermaid palette, internal contents
links and explicit input warnings. `docs/between-spreadsheets.md` maps all 32 public product
listings to partial coverage or an explicit gap. Hidden vendor formulas and tax
decision tools are not reproduced. The companion uses ordinary Excel formulas;
the main LAMBDA workbook and its published function count are unchanged.

The follow-up adds construction WIP, individual KPI awards, asset disposal,
approved exit pay, assessed-tax cash balances, investment cash flows, action
tracking and final-value FBT gross-ups. Mixed loans accept signed purpose
adjustments, packaging includes date reminders and amortisation supports supplied
first-period fractions. All 22 tabs share consistent colour roles, with Rhodesian
green for recorded completion and contrast checks for populated cells and
conditional styles. The companion has 42 internal navigation links.

#### Retention reconciliation template
Added `templates/retention-reconciliation.xlsx`, described in `templates/RETENTION.md`:
a standalone sheet that reconciles 3 fabricated contracts' opening retention plus
amounts withheld, less releases, against an independently supplied ledger balance.
It uses ordinary formulas, no macros or external links, and keeps the workpaper
incomplete for blank inputs, duplicate contract IDs, missing evidence and invalid dates
(#132).

#### Amortisation final period end

`oz.Amortiseλ` takes an optional `FinalPeriodEnd`, the day after the last timeline
period ends, for a sub-monthly timeline that stops before the loan does. It needs a
supplied timeline and must fall after its last date, and `oz.AmortiseλDV` checks it
the same way. Omitted, every schedule is unchanged.

### Changed

#### Licence changed to Apache-2.0

From v3.5.0, Ozzit is licensed under the Apache License 2.0 instead of MIT.
Anyone who redistributes the workbook or a derivative must keep the attribution in
`NOTICE`. v3.4.2 and earlier releases stay under MIT. The licence text moves from
`LICENCE` to `LICENSE`, the file name licence checkers look for.

#### Independent authorship

README and NOTICE state that Ozzit's functions were written by Ryan Duguid and that
Ozzit is not derived from any third-party workbook or library.

#### Workbook and templates restyled to the repository palette

`ozzit.xlsx` and both templates now use the colours of the README, logo, social card
and diagrams: black `#000000`, ivory `#FFFFF0`, platinum `#E5E4E2`, Tyrian purple
`#66023C`, crimson `#990024`, and Rhodesian green `#0F4B32` for passed checks only.
Titles, links and function cells move from `#5C2D91` to Tyrian purple, with function
cells on a pale Tyrian fill. Input cells are platinum, header-label bands ivory, and
text on dark fills ivory. Warnings, failed checks and the TOC length guard are crimson
on a pale crimson fill. Tabs follow the modules: Cover, TOC and Data Validation
platinum, dates black, financial functions, Australian tax and ratios Tyrian purple,
and array essentials crimson. The theme colours match, so Excel's colour picker,
hyperlinks and charts offer the same palette. The strapline grey and the templates'
blue input and green link text are unchanged. The cash-flow legend now reads "Blue
text / ivory fill". Only formatting changed: no formula, value or cached result moved.
`tools/postbuild/workbook_palette.py` applies the palette, with `--template` for the
workbooks in `templates/`.

#### Tools, checks and documentation

- `tools/postbuild/working_capital_days.py` adds the four working-capital functions
  to every store at once, on the pattern of the rate and date helpers pass. Its
  contract tests restore every store after a failed source, compile or workbook
  write, and refuse a store holding part of the change. `tools/postbuild/cover_label.py`
  accepts either earlier Cover label and writes 137 functions.
  `docs/ratio-definitions.md` gives the four functions' arithmetic and states the GST
  and period conventions.
- `oz.DBλ` and `oz.DDBλ` help now explains their fixed-length schedules for
  positive whole-number lives. Their final value brings total depreciation to
  cost less salvage. With cost 10,000, salvage 500 and life 10, DDB ends at 842.18;
  Excel's DDB gives 268.44 for that period. DB with a partial first year returns
  Life values, without Excel DB's extra final period. Native Excel confirmed
  these differences; calculations remain unchanged. The earlier review item
  is now recorded as a compatibility limitation, rather than a pending formula
  repair. Use Excel's built-ins when their per-period convention is required.
- DB, DDB and VDB help now permits zero salvage, which all three functions
  already accept. `oz.CurrentRatioλ` help removes two repeated asset entries
  and corrects 'expected to be liquidated'.
- `docs/ratio-definitions.md` records the arithmetic of the 38 ratio functions, the
  balance and period each argument should carry, and where a definition differs from
  the usual one: earnings per share, retention ratio, debt to equity, equity ratio,
  book value per share and price to book (the help asks for tangible book value). `tools/tests/test_ratio_definitions.py` holds the page to
  `src/Ratios.txt`. The page lists receivable, payable and WIP days and the cash
  conversion cycle as gaps; those functions are not added to the workbook.
- `docs/modelling-conventions.md` reads the library against the FAST Standard 02c
  (CC BY 4.0) and the ICAEW Financial Modelling Code (2024): named LAMBDA functions
  called from cells, nested `IF`s, dynamic arrays, `OFFSET` in the three `RangeToDA`
  functions, the GST functions' 0.1 fallback rate, the embedded 30.5 days a month,
  rounding and merged cells, each marked as followed, departed from or not
  applicable, with the reason. It claims no compliance.
  `tools/tests/test_modelling_conventions.py` fails when a figure it states changes.
- `tools/verify_sources.py` fails an argument default that tests a parameter inside
  `OR()` or `AND()`. It would have caught the GST and `oz.Movementλ` defects above,
  and it found the five defaults fixed after them. The occurrences still in `src/`, all
  scalar by design, are listed with their reasons, and an entry that no longer occurs
  fails too. It also runs about four times faster: module-local calls
  are qualified with one precompiled pattern rather than a pass per name.
- CI runs `tools/verify_help_spills.py`, which reports a demonstration sheet whose
  cached help no longer matches its function, and which now fails when it finds no
  help anchor to check. Verify and CodeQL runs outside pull requests are keyed on their
  commit, so a later push to `main` can no longer cancel or replace an earlier one's.
- Four test modules that passed only after other tests had run now pass alone, and
  the tests capture what the tools print. The postbuild idempotency test compares
  each pass with the committed workbook rather than with its own first run.
- `RELEASING.md` lists the 12 static gates CI runs. `llms.txt` no longer says two help
  tables are LAMBDAs or that the GST helpers work at 10% only.
- `llms.txt` follows the llmstxt.org layout, separates the 133 functions in v3.4.2
  from the 137 on `main`, and links the guides by absolute URL.
- mypy checks the tools against Python 3.10, the oldest version CI runs, and the unused
  `uv.lock` stub is gone. `oz.txt` is marked as generated.
- Earlier on `main`, among other changes: the whole library as one Advanced Formula
  Environment module in `oz.txt`, a reconciled retention movement template, an
  Excel-versus-pyxirr comparison of the cash-flow functions, retained native evidence
  for the v3.4.2 examples and its verifier, a gate on the workbook's web extension, and
  CI on Python 3.14.

### Fixed

#### Calculation changes

- The retention-ratio example in `oz.FinancialRatios!A61` now passes retained
  earnings and net income, showing 47.3% instead of 189.9%. The function and its
  help were already correct. Native Excel refreshes both the result and the
  formula displayed beside it.
- `oz.Amortiseλ` allocates each loan month by the reporting period's dates.
  A 24-month loan starting in January on a July financial-year timeline now puts
  6, 12 and 6 payments in those years, instead of 12, 12 and none. Uneven periods
  follow their actual dates too. Each period opens on its first monthly balance
  and closes on its last. Multiple-loan inputs now retain every monthly payment.
  Calendar cut-offs preserve February clipping and single-date timelines;
  `FinalPeriodEnd` still affects only sub-monthly timelines. All 1,002 native
  assertions and 19,446 cache comparisons pass in Excel 16.0 build 20430 on
  29 September 2026. The 24 added assertions include independently calculated
  annual, quarterly and multiple-loan vectors and unchanged-behaviour controls.
- `oz.LeaseRemeasureλ` compares liabilities before the payment due at the
  remeasurement date. With InAdvance TRUE, the adjustment includes that payment;
  the returned unpaid liability still excludes it. Unchanged payments no longer
  reduce the right-of-use asset. Supply CarryingLiability before paying the amount
  due that day; stop subtracting the revised payment as the previous workaround
  advised. Eight advance-payment regressions fail before the repair. Those cases
  and three arrears controls pass afterwards, with all 978 native assertions and
  19,446 cache comparisons passing in Excel 16.0 build 20430 on 29 September 2026.
- `oz.DebtSculptVariableLRVλ` treats each negative CFADS value as zero cash for
  debt service. A deficit no longer creates debt from a nil balance or reopens a
  repaid loan. Existing debt still capitalises unpaid interest. CFADS must be a
  numeric row; blanks, text and logical values now return a diagnostic instead of
  a downstream error matrix. Twelve new native assertions cover the cash floor
  and validation. All 967 assertions pass in Excel 16.0 build 20430 on
  29 September 2026, and all 19,446 cached values match.
- `oz.FinancialYearλ` defaults a blank StartMonth cell or empty text to July for
  its own row. With a blank month, 15 August 2026 now gives FY2027 instead of FY2026.
  Five native assertions cover blanks, mixed rows, the June/July boundary and the
  unchanged result for an explicit zero. All 955 assertions pass in Excel 16.0
  build 20430 on 29 September 2026; all 19,446 cached values match.
- `oz.GSTAddλ` and `oz.GSTExtractλ` default a blank Rate cell to 10% for its own row.
  v3.4.2 tested the whole column of rates with `OR()`, so one blank cell gave every row
  10%, zero-rated rows included.
- `oz.Movementλ` defaults a blank BeginningValues cell to 0 for its own row. In v3.4.2
  one blank cell set every row's opening to 0.
- `oz.PeriodRateλ` and `oz.AnnualRateλ` default a blank PeriodsPerYear cell to 12, and
  `oz.DateDifλ` a blank Unit cell to days, for its own row. `oz.IsOccurrenceDateλ` reads
  Repeats and LastOccurrence row by row too: a blank Repeats cell makes only its own row
  a one-off, and a text last date is read as a date whatever the other rows hold. v3.4.2
  tested each of these columns with `OR()`, as it did GST rates, so one blank cell gave
  every row the default, and one blank or date in a LastOccurrence column left text
  dates in the other rows unread. A column that is all blank now gives one default per
  row. All 12 added assertions pass in the 29 September 2026 native Excel run.
- `oz.DiminishingValueλ` and `oz.PrimeCostλ` refuse a Life that is not greater than 0
  with a message. A negative life wrote the whole cost off in one period, and a zero
  life divided by zero.
- `oz.DebtSculptFixedλ` and `oz.DebtSculptVariableλ` floor each period's debt service at
  zero. In v3.4.2 negative CFADS produced a negative payment, so the closing balance
  rose and row 3 showed the amount as a positive receipt: with CFADS of -300 against a
  DSCR of 1.2 it read 250 rather than 0. The rows also floor the amount owed, so a
  negative opening balance repays nothing, as in the balance calculation.
- `oz.Depreciateλ` ends a month-end timeline's last period at the month end. It used
  `EDATE`, which steps from 28 February to 28 March, so the period closed three days
  early and an asset brought into service in those days fell into no period.
- `oz.Amortiseλ` opens a period that holds several months on its first month's balance
  and closes it on its last month's, as `oz.Depreciateλ` already does for its opening
  row. A period of a sub-monthly timeline holds several months when `FinalPeriodEnd`
  extends it, or when a longer period follows shorter ones, and the balance rows added
  those months up: 10 weekly periods from 1 January 2026 with a final period ending on
  1 January 2027 opened the last at 37,942.09 rather than 7,546.58 and closed a loan
  repaid in December at 30,395.51 rather than 0. Interest and payment rows were right,
  and a period holding one month is unchanged. All 5 added assertions pass in the
  29 September 2026 native Excel run.

### Security

- CI installs ruff and mypy from hash-pinned requirement files, and the README links
  the security policy (#196).
- The 44 open SonarCloud findings are actioned: 4 fixed and 40 marked with their
  reasons (#202).
- The AFE and cached-value gates are hardened after a Qodo scan, including refusing
  duplicate AFE file paths (#146).
- `tools/verify_workbook.py` requires exactly one extension part in
  `xl/webextensions/`, so a release cannot ship a second or different add-in reference
  unnoticed (#155).
- Workbook tools resolve relationship targets under Open Packaging Conventions rather
  than by string prefix (#201).
- Verifiers report malformed inputs, unreadable workbooks and non-finite cached values
  as failures instead of tracebacks (#180, #214), and the module statement splitter and
  help-result number parser are fuzzed (#200).
- Workbook writes stage beside the target without touching unrelated files (#176), and
  the function index is validated before the workbook is replaced (#210).
- Release assets are scanned with VirusTotal (#192, #208), OpenSSF Scorecard results
  are published (#193), and Verify and CodeQL are enforced through self-checking
  aggregate jobs (#165).

## v3.4.2, 16 September 2026, Amortisation timelines, depreciation lives and inputs that spilled an error

### Corrections to the v3.4.1 workbook; no functions added

Calculation, refusal and help corrections to the v3.4.1 workbook, with tooling, test and
documentation work around them. `oz.Amortiseλ` counts calendar months on its default
timeline and refuses non-advancing supplied dates; `oz.DBλ` and `oz.DDBλ` return the full
depreciable amount for a one-year life and `oz.SLNλ` keeps fractional-life remainders.
Seven functions now return their own message or answer instead of spilling an Excel error
(zero DSCR in debt-sculpting, invalid terms in `oz.AmortiseBλ`, weekly or unrecognised
intervals in `oz.PeriodDiffλ`, and substring methods or zero factors in `oz.DepreciateλDV`).
The 2 diagnostic companions accept zero APR and sub-monthly timelines and check every
timeline gap; ratio, lease and `DATEDIF` help is corrected without changing calculations.
The library is still 133 LAMBDAs and 5 help tables. The Cover sheet's version label,
which still read 20 August 2026 and 130 functions, now states this cut's date and count,
and `tools/verify_cover.py` keeps it equal to `functions.csv` and this changelog.
The workbook is lighter: Excel's Check Performance pass removed 1,500 formatted empty
cells that sat outside the used range of 18 sheets (the `oz.Amortiseλ` and
`oz.SumAmortiseλ` sheets each carried over 100 empty formatted columns), and the Cover
loses 2 blank rows above its Introduction. No formula, cached value or help text changed;
the residue and sanitise passes then removed what the Excel save added.

- Ratio help limits PPE to assets meeting current classification criteria, requires
  weighted-average ordinary shares for basic EPS and follows the applicable DSCR
  covenant's income and debt-service definitions. The lease guide includes the lessor's
  initial direct costs when deriving the implicit rate. Calculation formulas are unchanged.
- `oz.Amortiseλ` refuses a supplied timeline whose dates do not advance by at least a day,
  with a single-cell message in the same style as the depreciation life refusal. The
  schedule is cropped to the last timeline date plus the gap before it, so a repeated or
  out-of-order date moved that end and admitted a different number of months: 1 January to
  1 June with 1 March repeated returned 5,772.61 of principal where the same span without
  the repeat returns 4,937.63. `oz.Depreciateλ` is deliberately not guarded the same way:
  it reads its period length off the first pair of dates and crops to `EDATE` of the last
  one, neither of which a later repeat moves, so the depreciation total is unchanged by a
  repeat (the repeated date still adds a column). An assertion pins that total, and
  `oz.DepreciateλDV` still reports such a timeline.
- `oz.Amortiseλ`'s default timeline counts calendar months, so a month-end start no
  longer loses its final repayment month (a 14-month loan from 31 January returned 13
  columns), and a one-month loan gets a one-date monthly timeline instead of `#REF!`.
- `oz.DBλ` and `oz.DDBλ` return the whole depreciable amount for a one-year life
  instead of `#CALC!`, which also reached `oz.Depreciateλ` as `#VALUE!`.
- `oz.SLNλ` keeps a fractional life's remainder in a final part-year column instead of
  dropping it (a 1.5-year life on 120 returned 80). `oz.Depreciateλ` now requires a whole
  number of years and its help and refusal message say so.
- `oz.OperatingRatioλ` help no longer lists COGS under OperatingExpenses, which the
  formula adds separately, and `oz.OperatingMarginλ` help defines operating earnings as
  revenue less COGS and the other operating expenses.
- `oz.CountCλ` and `oz.CountCUλ` return 0 for empty text and count a comma when a comma
  is the character asked for, instead of `#VALUE!` for either. A single character is now
  taken as itself rather than as a comma separated list, and the help says so.
- `oz.AmortiseλDV` accepts a zero APR and a sub-monthly timeline, and `oz.DepreciateλDV`
  accepts a sub-monthly timeline. Both parents calculate those inputs, so the companions
  were sending readers to change data that was already right. Each still refuses a
  negative APR and a timeline that does not advance, with wording that matches.
  `oz.DepreciateλDV` reads LifeInYears the way its parent does, so a fractional life is
  refused by the companion instead of passing a check its parent then fails.
- One divergence is left open. `oz.AmortiseλDV` refuses a timeline of fewer than 2 dates,
  which `oz.Amortiseλ` now reads as a one-month loan and calculates, so the companion
  still sends a reader to change data that is already right. Closing it means changing the
  companion's own check, which needs a formula pass and its own recalculation evidence.
- Both companions measure every consecutive timeline gap rather than the first one alone.
  A date repeated later in the row passed the check while the parent's approximate
  `MATCH` buckets both copies into one period: a 3-date timeline with the second date
  repeated returned TRUE from each companion and repaid 2,453.42 of a 10,000 loan.
- `oz.AmortiseBλ` requires a positive whole number of periods for Term and ModelPeriods.
  Term reaches `PMT` and ModelPeriods reaches `SEQUENCE`, so a zero, negative or
  fractional value spilled `#NUM!` in place of the function's own message.
- The debt-sculpting functions require a positive DSCR rather than a number of the right
  shape. DSCR divides that period's cash, so a zero returned `#DIV/0!` from
  `oz.DebtSculptFixedλ` and `oz.InterestLRVλ`; `oz.DebtSculptVariableλ` and
  `oz.DebtSculptVariableLRVλ` checked the DSCR row's shape alone, so one zero element
  returned `#DIV/0!` for the whole schedule.
- `oz.PeriodDiffλ` no longer divides by a months-per-period of 0. `"W"` never needed the
  month arithmetic and still returns its count of weeks, and an interval the function
  does not recognise returns `NA()` rather than `#DIV/0!`.
- `oz.DepreciateλDV` matches the method name exactly with `XMATCH`. `SEARCH` matched a
  substring, so `"D"` passed the companion and left the exact `MATCH` inside
  `oz.Depreciateλ` returning `#N/A`. The companion also refuses a factor of 0, which its
  own message already required and which otherwise reached `oz.DDBλ` or `oz.VDBλ`.
- `oz.DSIλ` help prints the 365-day multiplier its formula applies and states that the
  cost of goods sold is a full year's.
- `oz.PriceToBookRatioλ` help names its denominator as tangible book value per share and
  points at `oz.BVPSλ`, which keeps intangible assets; the `oz.BVPSλ` help says so too.
  Neither calculation changed.
- `oz.DateDifλ` help and the v3.4.0 entry below describe Excel's DATEDIF as a documented
  legacy compatibility function rather than an undocumented one. Microsoft publishes its
  syntax, arguments and the `MD` known issue. The warning about `MD` is unchanged.
- Thirty-seven native assertions cover the character counts, the 2 diagnostic companions
  and the timeline guard, so the acceptance baseline moves from 868 to 905.
- The v3.4.1 entry below records the `oz.ScheduleRatesλ` and `oz.ScheduleRatesByItemsλ`
  duplicate-date change it left out, and its assertion count is the 50 that were added
  rather than 48. The published release description is unchanged and still omits both.
- The v3.1.0 entry gives the sizes of the files that exist, 439,008 bytes in the tag and
  439,056 bytes in the uploaded asset, and marks its earlier 440,590 as unsupported. The
  v2.6.0 entry dates the whole-repository MIT change to v3.2.0, which is where `LICENCE`
  and `ATTRIBUTION.md` agree it happened.
- `verify_sources.py` normalises the stored-form markers outside string literals only. It
  read `"[0]!FY"` and `"FY"` as the same definition, so a changed help string could pass.
- `verify_index.py` and `verify_previous_names.py` reject a duplicate function row rather
  than letting a later row replace an earlier one. A contradictory duplicate passed both.
- `tools/postbuild/rate_date_helpers.py` writes the source modules inside its recovery
  block, so an interrupted run leaves none of them applied, and it reads the supplied
  index before reporting the pass already applied. An index missing one of the 4 rows
  exited 0 and left it missing.
- `refresh_cache.py` bounds its PowerShell call and reports a missing interpreter, so a
  modal Excel dialogue no longer holds the gate open indefinitely. `refresh_cache.ps1`,
  `dump_values.ps1` and `excel_selftest.ps1` force `AutomationSecurity` to
  `msoAutomationSecurityForceDisable` rather than `Low`, as the 2 other native scripts
  already did. A recalculation needs no macros and each takes its path as a parameter.
- `verify_previous_names.py` validates both columns up front and reads every cell through
  a default, so a malformed `functions.csv` fails with the gate's own diagnostic instead
  of a `KeyError`, `AttributeError` or `IndexError` traceback. `verify_signatures.py`
  compares the bare name the label produces, so a namespace-qualified About row reaches
  the shared-description check rather than being skipped.
- `polish_workbook.py` counts only an inserted shared-string reference, not a repointed
  cell, which used to raise the expected shared-string count for a workbook that gained
  none. `excel_cash_flow_selftest.ps1` checks the workbook hash outside its `finally`, so
  a throw there no longer replaces the assertion failure already in flight.
- The postbuild run order lists `aasb16_leases.py`, which writes `src/Financial.txt`, the
  defined names and `functions.csv` and was missing from it.
- Two comments corrected: the palette pass rejects an unstable colour before its first
  write, not on a second run; and the self-test's uneven timeline alternates 5 and 20
  days, with `InterestLRVλ` solving in closed form rather than iterating.

## v3.4.1, 13 September 2026, Actual/Actual day counts and stricter debt-sculpting inputs

### Corrections to the v3.4.0 workbook; no functions added

Three calculation corrections and one help-text change to the v3.4.0 workbook, with
tooling, test and documentation work around them. `oz.DayCountRateλ` under
Actual/Actual now divides each calendar year's days by that year's length, including
periods that span several years; v3.4.0 returned 0.30027 rather than 0.3 for 3
whole calendar years at 10%. The 2 variable debt-sculpting functions refuse
malformed inputs instead of dropping rows. `oz.ScheduleRatesλ` and
`oz.ScheduleRatesByItemsλ` take the last of several rates sharing one effective date
rather than the first. The lease guidance distinguishes nominal and effective annual
rates. The library is still 133 LAMBDAs and 5 help tables.

- Ruff checks `E4`, `E7`, `E9`, `F` and `I` rather than `E9` and `F82` alone, so
  unused imports, unused locals, loose statement style and import order are gates
  instead of conventions. Line length stays 100. The findings are fixed: sorted
  imports, an explicit `# noqa: E402` on each import that has to follow a
  `sys.path` insert, and one lambda assignment turned into a function.
- Dependabot watches the Python manifest as well as the GitHub Actions, with a
  weekly grouped `pip` entry matching the sibling repositories. It has nothing to
  raise until `pyproject.toml` declares its first dependency; the entry is there so
  that dependency is covered from the commit that adds it.
- The postbuild passes share one reader, `tools/postbuild/workbook.py`: opening the
  archive, reading whether a pass is already applied, and replacing a table of text
  swaps. That replaces 9 copies of the archive read, 2 near-identical copies of
  the applied-or-absent check and 4 `apply_swaps` under 4 signatures. Every
  pass writes the same bytes as before, checked by running the full run order and
  the 6 verification gates over the same inputs and comparing.
- The one-shot v3.0.0 migration moved to `tools/frozen/transform_from_earlier.py`
  and is excluded from the lint, type-check and test gates. It ran once against an
  input this repository does not ship, hardcodes the date it was run, and stops at
  v3.0.0, so it is kept for provenance only; ATTRIBUTION.md says so. Its 449-line
  test rebuilt the script through the AST to avoid running it and is removed.
- The 4 day-count conventions behind `oz.DayCountRateλ` now have direct tool
  tests: 22 cases covering 30/360, Actual/360, Actual/365 and Actual/Actual, with
  a leap year and a period spanning several years, each checked against a year
  fraction worked out by hand. The tests pin the shipped LAMBDA text as well, so
  a change to the arithmetic cannot pass silently.
- The README states the SHA-256 of the tracked `main` workbook, which a tool test
  keeps equal to `release/workbook-base.json`, so a reader can check the file they
  hold. Between v3.4.0 and this release it sat beside the v3.4.0 asset digest.
- Debt sculpting rejects inputs with extra rows or mismatched period counts instead
  of silently dropping data. Fixed and variable debt schedules use the same shape
  checks; valid schedules and blank optional period-rate defaults are unchanged.
- Actual/Actual day counts use each calendar year's length, including periods
  spanning several years. Whole intervening years contribute exactly one each.
  The source and the rate-helper builder carry the same correction.
- The cash-flow template averages closing-cash variances over the same fully
  actualised weeks it counts. Partial weeks no longer inflate the average.
- `oz.ScheduleRatesλ` and `oz.ScheduleRatesByItemsλ` search their effective dates in
  reverse, so where several rates carry the same effective date the last one wins.
  v3.4.0 returned the first. Two assertions cover it. Rates with distinct effective
  dates are unaffected.
- Added 50 native library assertions and a separate 8-case native cash-flow
  gate covering blank, zero, partial and complete actuals. The template gate closes
  without saving and checks that the workbook bytes are unchanged. The acceptance
  baseline moves from 818 assertions to 868, all 50 of them hand-written.

- The cached-value verifier now fails when any cached cell is missing from the
  Excel dump, even when the total remains above the minimum and every sheet is
  represented. A regression test covers complete, incomplete and stale dumps.
- Lease guidance distinguishes nominal and effective annual rates and points to
  `oz.PeriodRateλ` for effective-rate conversion. The guide, inline help and lease
  builder use the corrected wording. The workbook and AFE store are synchronised;
  calculation formulas and all 19,444 cached values are unchanged.
- The function guide records 14 Dates and 46 Financial named formulas, and 94 names
  without dedicated worksheets. The release checklist includes the pinned Ruff
  check alongside the existing gates.
- A [native rolling-sum benchmark](docs/rolling-sum-benchmark.md) found that a
  cumulative-total alternative was faster on long rows but changed text handling
  and lost small values after a large value. The current formula is retained.

## v3.4.0, 6 September 2026, rates, day counts and a DATEDIF replacement

### Four functions added and 3 changed; the workbook is otherwise v3.3.0

Four LAMBDA functions added, taking the library from 129 to 133 LAMBDAs
(134 to 138 named formulas, including 5 help tables), and 3 changed. Each
came out of comparing the library against the public 5g function gists on 6
September 2026; the ideas were taken and every definition written and tested here.
No worksheet was added or changed, so all cached values are the ones v3.3.0 shipped.

- **`oz.ROEλ` divided by closing equity.** Return on equity is net income over
  average shareholders' equity, which is what its own help and the Investopedia page
  it links describe. It now takes an optional third argument, OpeningEquity, and
  divides by the average of opening and closing when it is given. Called with 2
  arguments, or with a blank opening cell, it returns exactly what it did before,
  so the ratios worksheet's cached value stands.
- **`oz.PeriodRateλ(AnnualRate, [PeriodsPerYear])` and
  `oz.AnnualRateλ(PeriodRate, [PeriodsPerYear])`.** The 4 AASB 16 functions take
  a rate per period, and anyone holding an annual incremental borrowing rate had to
  convert it by hand. These are the 2 directions of
  `(1 + annual) ^ (1 / periods) - 1`, and the self-test proves them against
  Excel's own NOMINAL() and against each other on random rates.
- **`oz.DayCountRateλ(Timeline, APR, [Convention], [EndDates])`.** One interest
  rate per timeline period under 30/360, Actual/360, Actual/365 or Actual/Actual,
  with Actual/Actual splitting a period at 1 January so each part is counted over
  its own year's length, the ISDA rule.
  Every debt path in the library charged a flat twelfth of the APR; Australian
  facilities are mostly quoted Actual/365. The 2 variable debt sculpting
  functions, `oz.DebtSculptVariableλ` and `oz.DebtSculptVariableLRVλ`, take the
  result through a new optional PeriodRates argument, and when it is given APR and
  MonthsPerPeriod are ignored.
- **`oz.DateDifλ(StartDate, EndDate, [Unit])`.** Excel documents DATEDIF as a
  legacy compatibility function and warns that its MD unit can return a negative
  or wrong count around month ends. This one
  counts a month as complete when EDATE() of the start date has arrived and takes
  every remainder from that same anniversary. Where DATEDIF is right, on start
  days up to the 28th, the self-test proves the 2 agree on random dates.
- **Randomised self-test checks.** `tools/excel_selftest.ps1` grew a `Fuzz` helper
  that draws fresh inputs for every trial, compares a function with an independent
  Excel formula and prints the inputs that produced any miss. Twenty-three of them
  cover the amortisation, lease, depreciation, ratio, rate, day count, date and debt
  sculpting functions: the class of arithmetic defect that reading a definition
  does not find. The first run caught one in `oz.DayCountRateλ` before it shipped:
  on an end-date timeline the first period's start was stepped back with EDATE(),
  which from 28 February lands on 28 January rather than 31 January.
- **`tools/postbuild/rate_date_helpers.py` added.** It adds the 4 functions to
  the src modules, their About tables, the defined names and functions.csv on the
  AASB 16 pass's pattern, rendering the stored forms through `compile_sources.py`
  rather than carrying a renderer of its own.

## v3.3.0, 6 September 2026, 10 function repairs and a workbook Excel will open

### The workbook on main between 2 and 6 September could not be opened by Excel

Every static gate passed the workbook that PR 64 merged on 2 September, and Excel
refused it with 'Unable to get the Open property of the Workbooks class'. Two
independent causes, found by transplanting parts between the v3.2.0 asset and main
and opening each variant in Excel:

- **`oz.Depreciateλ` was 8,384 characters.** Excel refuses any workbook whose
  defined name runs past 8,192 characters and says nothing about why. The compiler
  rendered the rewritten definition with a space after every comma and bracket;
  the v3.2.0 form of the same function, stored by Excel, carried none. The
  compiler now drops layout whitespace from a definition that would otherwise
  cross the limit (7,814 characters for this one), refuses to write one that still
  does, and `verify_workbook.py` fails the workbook on the same condition, with a
  test that proves it.
- **`remove_residue.py` deleted the differential formats the tables use.** The
  pass collected `dxfId` references from the worksheets and the table styles and
  never looked in `xl/tables/`, whose `dataDxfId`, `headerRowDxfId`,
  `totalsRowDxfId` and border attributes index the same collection. It dropped 102
  of 168 formats and renumbered the rest, so every table pointed past the end of
  the collection. The pass now reads every `DxfId` attribute in the tables as
  well, and its put-back test shifts and restores the table references too.

Three more defects surfaced once Excel could open the file, none visible to a
static gate:

- **Two Debt help examples were not valid Excel.** `oz.DebtSculptVariableλ` and
  `oz.DebtSculptVariableLRVλ` printed `{6%,6%,6%}` as their APR argument, and an
  array constant cannot carry the per cent operator, so the native self-test's
  generated assertions for those examples could not even be entered. The
  examples now read `{0.06,0.06,0.06}`.
- **The generated help assertions for the 3 `…λDV` validators called a
  function that does not exist.** The generator wrote the λ as `$L` inside a
  double-quoted PowerShell string, and PowerShell reads `$LDV` as one variable,
  so `oz.Amortise$LDV()` reached Excel as `oz.Amortise()`. The generator now
  writes `${L}`, and the assertion accepts what a validator actually answers
  with no arguments: TRUE (Amortise, Corkscrew) or a column of messages
  (Depreciate), never an error.
- **Excel's save disturbs 3 things the postbuild passes assumed fixed.** It
  stores a string literal over 255 characters as `_xlfn._LONGTEXT("…","…")`
  (6 defined names; `verify_sources.py` then rejected the workbook), it
  renumbers the worksheet parts when a sheet has been removed (so
  `sheet_names.py`'s fixed `sheet25.xml` pointed at another sheet), and it leaves
  11 named cell styles unused. `sanitise_workbook.py` now folds the long
  literals back, with a test; `sheet_names.py` resolves both worksheet parts by
  sheet name; and `remove_residue.py` runs again after any Excel save, which
  `tools/postbuild/README.md` now says.

The workbook was regenerated from the v3.2.0 asset through the documented
postbuild chain with the corrected passes (the same chain reproduces the 2
September file byte for byte when run with the old passes), the stale help caches
were refreshed in Excel, and the full native gates were run on the result; the
counts are in the release notes. `tools/tests/postbuild/test_help_corrections.py`
now writes its rewritten sources with LF so the suite passes on a Windows clone.

### 13-week cash-flow forecast template

`templates/13-week-cash-flow-forecast.xlsx` is documented as its own deliverable: a README section near the top and the guide in `templates/README.md`. It is a standalone native-formula workbook for weekly liquidity planning, separate from `ozzit.xlsx` and its `oz.` functions. It ships in the tagged source archive at that path. The uploaded release bundle stays the 3 files `RELEASING.md` defines (`ozzit.xlsx`, `provenance.json` and `SHA256SUMS`), so the template is not a fourth release asset. Its arithmetic has not been through the workbook gates, which cover `ozzit.xlsx` only.

### Functions that returned wrong answers on ordinary inputs

Every change below was made in `src/` and compiled into the workbook with the new
`tools/compile_sources.py`. No cached value was touched: each rewritten function was
re-implemented in Python and run over its demonstration sheet's inputs, and every
cached cell it feeds came back unchanged (Periodsλ, both by-item schedulers,
Movementλ, RollingSumλ, IsOccurrenceDateλ across 2,190 cells, SumPeriodsλ, and the
depreciation aggregation over 300 randomised timelines). The native gates were
run on the v3.3.0 candidate after the 2 defects above were repaired.

- **`oz.Depreciateλ` no longer errors on a disposal before the end of life.** It
  expanded the monthly allocation to the months until disposal, and `EXPAND` cannot
  shrink, so an early disposal returned `#VALUE!` for every asset. The demonstration
  sheet sidestepped it by disposing of each asset a year after its life ended. A
  disposal before the end of life now stops the schedule there and writes the remaining
  book value off in that month; a disposal after it pads with nought and writes the
  salvage value off, as before.
- **`oz.Amortiseλ` builds its default timeline from every loan.** It mapped over the
  loan count as a scalar, so the timeline ended with the last loan and cropped any
  earlier, longer one. A text start date is now read as a date too.
- **`oz.IsOccurrenceDateλ` finds monthly, quarterly, semi-annual and annual items that
  start on the 29th, 30th or 31st** in shorter months, on the month's last day. The
  annual test compares month and day rather than a locale-dependent `TEXT` format.
- **`oz.PeriodLabelλ`'s ISO week label carries the ISO year**, the year of the
  week's Thursday, so labels no longer mis-sort at every year end.
- **`oz.FinancialYearλ` reads a text date** like every other Dates function, and a
  blank cell still returns a blank.
- **`oz.ScheduleRatesByItemsλ` and `oz.ScheduleValuesByItemsλ` score an item with
  no rows in the schedule as nought** rather than `#CALC!`. Neither recurses any more:
  the rates scheduler reduces over the items and the values scheduler is one matrix
  product. Both drop the internal `DoNotUse` counter from their parameter lists.
- **`oz.IsInListλ` and `oz.IsInListUλ` search a row, a column or a grid,** and treat
  `*` and `?` as ordinary characters. `MATCH` needed one dimension and honoured
  wildcards, so a grid returned FALSE for everything. Their Name Manager comments,
  copied from `oz.IsBetweenλ`, now describe them.
- **The Debt module returns errors instead of the help table.** All 5 functions
  swapped any error in the result for their help, so a DSCR of nought or a cash-flow
  row one column short produced help rather than an error. They now show help only
  when a required argument is omitted, the messages when one fails validation, and
  the error otherwise.
- **`oz.CashRatioλ` spills a 2-column help** again: one row lacked its separator,
  so `TEXTSPLIT` padded every other row's third column with `#N/A`.
- **`oz.SumPeriodsλ` drops a date before the first period start** instead of erroring
  the whole row.

### Calculation that scales

- **The Debt module no longer recurses.** Every schedule solved its closing balance by
  calling itself once per model period and stacking the result at each level, so a
  long model reached Excel's recursion limit. `SCAN` now carries the closing balance
  and every other row is read off it; the arithmetic and the row layout are unchanged
  and the self-test's balance identities still hold. `oz.InterestLRVλ` iterated a
  linear fixed point to a tolerance of 0.01; it is solved in closed form, which
  reproduces its documented 222.90 and every self-test value. With nothing recursing
  by name, the module joins the Advanced Formula Environment store, and
  `verify_afe.py` requires all 6 modules.
- **`oz.Depreciateλ`, `oz.Amortiseλ` (on sub-monthly timelines) and `oz.SumPeriodsλ`
  aggregate months into periods with one matrix product** rather than a full indicator
  scan per output cell.
- **`oz.Periodsλ` lifts over arrays** instead of counting the whole input 3 times
  per cell; a single date or interval code applies to every element, and an unknown
  code is still `#N/A`.
- **`oz.CorkScrewReversalλ` and `oz.Movementλ`** are a `SCAN` over the closing balance
  and one subtraction of the array from itself shifted a column. **`oz.LabelAmortiseλ`**
  builds its labels cell by cell, and **the 4 rolling functions** take each window
  directly rather than copying the whole prefix, sizing by `COLUMNS` in all 4.
  `oz.Amortiseλ` reduces over its loans instead of recursing.

### A compiler from `src/` to the workbook

- **`tools/compile_sources.py` added.** It renders every definition in `src/` into the
  form `xl/workbook.xml` stores (the `_xlfn.`, `_xlws.`, `_xlop.`, `_xlpm.` markers,
  `SINGLE()` for `@`, `oz.` on library calls, Excel's case for names it recognises),
  proves each rendering reproduces its source through `verify_sources.py`'s own
  comparison, refuses any identifier it cannot classify, writes only the definitions
  that changed, sets each Name Manager comment from its source header (Excel's 255
  character limit included) and regenerates `functions.csv`. Run before every other
  view; on the tracked sources it reproduces all 134 stored definitions without a
  change.
- **`tools/verify_help_spills.py` added.** The help a demonstration sheet's `=oz.Nameλ()`
  anchor spills is the one result that can be predicted without a formula engine, and
  nothing in the CI sequence looked at its cache: a help change compiled into the workbook
  left the old table on the sheet until Excel recalculated, and only `verify_cache.py`,
  which needs Excel, could say so. The tool models TRIM and TEXTSPLIT over the stored
  literal and reports every cached help that no longer matches its definition. It only
  reads: a stale help is refreshed by `tools/refresh_cache.py` in Excel, as the
  cached-value rule requires, and the 10 helps this release changed are stale until that
  runs. On every other anchor the model reproduces Excel's own cache exactly, which is
  what proves it.

### The native self-test covers every function

- **`tools/generate_selftest_examples.py` and `tools/selftest_examples.ps1` added.**
  The self-test named 20 of the then 134 named formulas and evaluated none of the worked
  examples the help prints, which is how 2 functions shipped for several releases
  returning the opposite of their own example. The generated fragment, dot-sourced by
  `excel_selftest.ps1`, calls every function for its help and evaluates every worked
  example that stands on its own: a printed number within half its last digit, a
  boolean, a list or grid by count and total, a label exactly, a date, or a shape. Totals
  and tolerances are exact decimal sums of the printed digits, so every Python version
  writes the same fragment. The baseline moves from 438 assertions to 730, and the tool
  tests fail when the fragment is stale. The 3 Debt help assertions search for their row rather than index it.

### Residue and determinism

- **`tools/postbuild/remove_residue.py` added.** It removes the hidden FMTs sheet (a
  134-row table for a VBA styler that does not exist here), the 38 per-sheet
  Description custom properties readable only from VBA, and the stale declaration on
  the Excel Labs reference that the workbook contains custom functions; prunes the 102
  unused differential formats and 32 unused named cell styles, renumbering every
  reference; and freezes the label columns on the 6 demonstration sheets that run to
  hundreds of columns. The workbook drops from 211 parts to 169 and from 443,448 to
  430,497 bytes.
- **`sanitise_workbook.py` pins session state.** Every Excel save wrote the account
  that saved, the save time, the window's size and position and the Excel build, so 2
  saves of the same content never had the same bytes. The last editor is now the
  workbook's creator, the modified stamp the archive date, the window fixed and the
  build and revision pointer dropped.

### Documentation

- **`README.md` describes `oz.Amortiseλ` as it is:** the walkthrough gave it a
  4-argument signature and a 5-column schedule it never had.
- **The implicit-rate advice converts.** `oz.IRRλ` wraps `XIRR` and returns an annual
  rate; the lease functions take a rate per period, and the README and the lease help
  now say how to convert.
- **Help copy corrected:** `oz.DebtToAssetRatioλ` described its total assets as
  equity; `oz.RetentionRatioλ` printed a 189.9% retention; `oz.OperatingCashFlowRatioλ`
  repeated the current ratio's description; `oz.DebtRatioλ` and `oz.DebtToAssetRatioλ`
  now say they compute the same ratio; the timeline helps that promised a row or a
  column say which; `oz.BVPSλ` checks its preferred stock argument like its siblings;
  the Debt module carries the FUNCTION, WEBPAGE and `=oz.` example rows every other
  module does; and the misspellings (Decond, minumum, preceed, Incluces, receovables)
  are gone.

### Functions that disagreed with their own help

- **`oz.IsBetweenEλ` and `oz.IsBetweenUλ` now apply the `Inclusive` default they
  document.** Neither bound the argument, and an omitted LAMBDA argument evaluates as
  an empty value, so `IF( Inclusive, ...)` took the exclusive branch and both returned
  the opposite of their own printed example: the help says `=oz.IsBetweenEλ(2, 2, 4)`
  is TRUE and Excel returned FALSE. The binding added is the one Dates' `oz.IsBetweenλ`
  has carried all along. The demonstration sheet named `oz.IsBetweenEλ` computes with
  `oz.IsBetweenλ`, so no cached value changes.
- **`oz.CorkscrewλDV` prints its diagnosis instead of `#VALUE!`.** `Errors2Show`
  multiplied both message arrays by an undocumented sixth argument, `Diagnostics`.
  Nothing told a caller to supply it. `verify_signatures.py` already reports that this
  function carries neither a FUNCTION line nor a parameter table. Omitted, the argument
  evaluated as 0, so a real problem fell through to `CHOOSE`'s third branch and
  `=oz.CorkscrewλDV(0, {"a","b"})` returned `#VALUE!` where `oz.AmortiseλDV` and
  `oz.DepreciateλDV` name the fault. Those 2 never carried the multiplier, so the
  parameter is now gone.
- **Four worked examples corrected.** `oz.Movementλ`'s passed 3 arguments to a
  2-parameter LAMBDA, so it could not be evaluated. `oz.Reversalλ`'s printed the
  negated input, `-100,-110,-130`, where the function returns the reversal one period
  later, `0,-100,-110`. `oz.PeriodDiffλ`'s printed 1 for a span its formula counts as
  2. `oz.AboutFinancialλ` and `README.md` listed Book Value among the rows
  `oz.SumDepreciateλ` totals, a row that falls to the `SWITCH` default and stays 0.
- **Five static strings, read by 6 cells, repeat a corrected claim and are corrected
  with it.** A label or description column is typed into the sheet, not spilled into
  it: the cell has no formula and sits under no spill anchor, so Excel never refreshes
  it and correcting the defined name alone would have left the old sentence on screen.
  The `oz.FinancialRatios` label column named `Aboutλ`, `DSIRatioλ` and
  `DividendPayoutRatioλ`, 3 pre-rename names for `oz.AboutRatiosλ`, `oz.DSIλ` and
  `oz.DPRλ`. The TOC row for `oz.SumDepreciateλ` and the heading of its own
  demonstration sheet share the one string that listed Book Value. And
  `oz.IsOccurrenceDateλ`'s sheet wrote its signature out with a fifth argument,
  `[Diagnostics]`, that the LAMBDA does not declare and its own FUNCTION line does not
  show.
- **`oz.AboutDatesλ` no longer sends readers to functions that do not exist.** Its
  DIAGNOSTICS block told them to insert `DV` and type `CountDOWλDV( Start, End, 1)`.
  The library declares 3 `λDV` functions, all in Financial, and no release ever
  defined a Dates one, so every call it named returned `#NAME?`.
- **`oz.AboutRatiosλ` names `DSIλ` and `DPRλ`,** the names the library declares,
  rather than the pre-rename `DSIRatioλ` and `DividendPayoutRatioλ`.
- **`verify_signatures.py` now checks the About tables.** Its docstring already
  promised that every function named in a help must be one the library declares, but
  the not-a-LAMBDA guard skipped the 5 About tables before that check ran, which is
  the hole the 12 names above lived in. The label column is checked too, since an
  About table names a function without a following bracket.
- **`tools/postbuild/help_corrections.py` added.** It applies every correction to the
  defined names in `ozzit.xlsx` and to `src/` together, refreshes the 2 cells caching
  the corrected examples on their demonstration sheets and the 5 shared strings the
  static label and description cells read, and reports 'already applied' on a second
  run.
- **`.editorconfig` exempts `src/*.txt`.** `verify_afe.py` compares those files with
  the workbook's Advanced Formula Environment store byte for byte, and the `[*]` rules
  told every editorconfig-honouring editor to trim the 1,592 lines of alignment padding
  on save and add the final newline `src/Ratios.txt` does not carry.

## v3.2.0, 30 August 2026, release bundles, AASB 16 leases, MIT throughout

### Deterministic release candidate staging

- **`tools/prepare_release_bundle.py` added.** From a clean candidate it copies the exact tracked workbook into a fresh external staging directory, reruns the 6 workbook-bound gates and emits only `ozzit.xlsx`, canonical `provenance.json` and canonical `SHA256SUMS`. A second mode independently verifies the closed inventory, hashes, base lock and gate evidence. The tool neither tags nor publishes, refuses to overwrite a destination and cleans an unpublished staging directory after failure.
- **The shipped workbook now has an explicit byte lock.** `release/workbook-base.json` records its SHA-256, byte length, Git blob and last workbook-changing commit. This is honest copy-only provenance: the post-v3.0.0 process still does not regenerate the present workbook from the earlier workbook.
- **The binary migration is recoverable.** `ozzit.xlsx` remains tracked until one release asset has been published, downloaded independently and matched to both its checksum and exact signed tag. Removing it, rewriting history or force-pushing is outside this change.
- **Release counts and tests are current.** The release guide now names all 10 gates and the 438-assertion native baseline. Sixteen release-bundle regression contracts cover deterministic output, tampering, closed inputs, base drift, Git-history binding, shell avoidance, output isolation, no-overwrite behaviour and failure cleanup.

### AASB 16 lease functions

Four lessee functions, the library's first coverage of an accounting standard rather
than a tax rule. Nothing existing changed: no formula was rewritten, no worksheet was
added, and all 20,228 cached values are the ones v3.1.0 shipped.

- **`oz.LeaseLiabilityλ(Payments, Rate, [InAdvance])`.** Present value of the lease
  payments not paid at the commencement date, AASB 16 paragraph 26. `Rate` is the rate
  per period. With `InAdvance`, the first supplied payment is made at the measurement
  date and excluded from the liability; the remaining payments start one period later.
- **`oz.LeaseScheduleλ(Payments, Rate, [InAdvance])`.** Unwinds that liability into
  opening, payment, interest and closing rows. The payment row omits an in-advance
  measurement-date payment, then each remaining payment follows a period of interest.
- **`oz.ROUScheduleλ(Cost, Periods)`.** Straight-line right-of-use asset, returning
  opening, depreciation and closing rows. It takes a cost rather than assembling one,
  because paragraph 24 adds 4 components a schedule cannot infer.
- **`oz.LeaseRemeasureλ(RevisedPayments, Rate, CarryingLiability, CarryingROU,
  [InAdvance])`.** Remeasures the liability for revised payments under paragraph 42(b),
  at the unchanged discount rate paragraph 43 requires. Paragraph 39 takes the
  adjustment to the right-of-use asset and the rest to profit or loss once that asset
  reaches nil, so the fourth row it returns carries that remainder.
- **They are arithmetic, not determinations.** None of them decides the lease term,
  what counts as a lease payment, or whether an arrangement contains a lease. Every
  paragraph reference was read against the AASB 16 compilation on 24 August 2026, not
  carried across from a search result.
- **`tools/postbuild/aasb16_leases.py` added.** One spec per function generates both
  the published source and the stored defined name, rather than the 2 being written
  in parallel and left to drift. Each generated definition is round-tripped through
  `verify_sources.py`'s own comparison before anything is written.
- **`sync_afe_store.py` now synchronises `projectNames`, not only the module texts.**
  The Advanced Formula Environment store holds 2 views of the library and
  `verify_afe.py` gates both, but only one was ever written. Adding a function
  therefore failed that gate with the index 4 names short. A name still shipping
  keeps its place, a new one is filed after the last name from its own module, and a
  name that no longer ships is dropped.
- **`excel_selftest.ps1` grew from 259 assertions to 438.** The liability is checked
  against Excel's own `NPV`, an independent oracle rather than a restatement of the
  same arithmetic. The schedule is checked by identity across 4 rates, 4 term
  lengths and both timings: it closes to nil, each opening is the closing before it,
  and every period reconciles. Both identities name a row, because a whole-block total
  cancels the row under test.



- **Per-function revision histories removed from `src/`.** 125 `REVISIONS` comment
  blocks across Dates, Essentials, Financial, Ratios and Utilities, 417 lines of
  revision notes that git history now supersedes. A comment that also carried a `NOTE` keeps the
  NOTE, which is what preserves the Diarmuid Early maths citation on `oz.IntOnIntλ`.
  No formula body was read or rewritten, and all 130 functions still reproduce.
- **The Advanced Formula Environment store and the workbook creator metadata cleared.**
  `docProps/core.xml` now credits the Ozzit project alone, and the AFE store was
  resynchronised from the stripped `src/`.
- **`tools/postbuild/strip_revision_history.py` added.** It applies all 3 edits
  together, asserts the expected block count per module, and reports 'already applied'
  on a second run. It reproduces the hand-applied result byte for byte. A build that
  starts from Ryan Duguid's earlier workbook still emits the blocks at v3.0.0, so this pass is
  what removes them.
- **MIT now covers the whole repository.** `ozzit.xlsx`, `src/` and `functions.csv`
  are no longer carved out. `ATTRIBUTION.md`, `README.md`, `RELEASING.md` and
  `llms.txt` were rewritten to match and no longer carry the earlier product name.
- `verify_workbook.py` bans the earlier product branding in the workbook, and
  `test_repository_policy.py` fails if any tracked file reintroduces it.

## v3.1.0, 22 August 2026, FY27 examples, dark styling, help corrections

This release ships everything since v3.0.0: the 20 August restyle and clean-up,
the GST scope note, the help copy-paste corrections, and the repository
baseline that grew around them.

- **`oz.GSTAddλ` and `oz.GSTExtractλ` now spill the legislative scope note.** Their
  inline help carries a NOTES! block after DESCRIPTION: the 10% default and
  one-eleventh extraction, GST Act 1999 ss 9-70 and 9-75, and that the helpers
  apply arithmetic only. The About table and Name Manager comments stay the
  one-line descriptions. `tools/postbuild/gst_help_text.py` applies the insert
  to the committed workbook and `src/`; it does not run through the v3.0.0
  transform.

- **`oz.CorkscrewλDV` described `oz.Depreciateλ`.** Its Name Manager comment, source
  header and `functions.csv` row were copied from the neighbouring DV function. The
  LAMBDA takes Opening and Flow1 to 4; the comment now says Corkscrewλ.
- **`oz.AboutFinancialλ` described `oz.RollingAvgλ` as a maximum.** The About table
  reused `oz.RollingMaxλ`'s sentence. It now matches the dedicated RollingAvgλ help:
  averages of a moving window, not a maximum.
- **`oz.CountColsλ`, `oz.CountColsUλ`, `oz.CountAColsλ` and `oz.CountAColsUλ` were
  indexed as row functions.** Source help already said column; the workbook comments
  and `functions.csv` still said 'each row', which is what `CountRowsλ` correctly
  says. The index now says column.
- **`oz.Corkscrewλ` and `oz.CorkScrewReversalλ` still advertised `<Coming Soon>` as
  their WEBPAGE.** Every other function points at the repository; they now do too.
- **A Corkscrewλ revision comment dated the help rewrite 1 May 2924.** That is a
  mistyped 2024. Source comments are stripped before the src-vs-workbook check, so
  only the comment changes.

- **`oz.CurrentRatioλ` and `oz.ROIλ` linked their neighbours' articles.** Their
  WEBPAGE rows carried `oz.CashRatioλ`'s cash-ratio URL and `oz.ROEλ`'s
  return-on-equity URL, the same copy-paste class as the help fixes above. Each
  now points at its own Investopedia article (`currentratio.asp`,
  `returnoninvestment.asp`). `tools/postbuild/help_links.py` applies the swap to
  the defined names and `src/Ratios.txt`; the ratio functions have no
  demonstration sheets, so no cached help needed refreshing.

- **The `oz.SumContains` tab is now `oz.SumContainsλ`.** It was the only
  single-function demonstration sheet named without the λ its function carries
  (the sheet's own title drawing already read SumContainsλ). The rename lands in
  the sheet element, both table-of-contents hyperlinks, the cached
  `CELL("filename")` title on the sheet, the titles list in `docProps/app.xml`
  and the contents-table row, applied by `tools/postbuild/sheet_names.py`.

- **The repository baseline that grew alongside the workbook is now recorded.**
  Since v3.0.0 the repo also gained: `LICENCE` as the verbatim MIT text so
  GitHub detects the licence, with its scope statement moved to `ATTRIBUTION.md`
  and the README; `RELEASING.md`, `SECURITY.md` and a CodeQL workflow;
  `llms.txt`; `.editorconfig`, `.mailmap` and `CODEOWNERS`; CI job timeouts; a
  social-preview card in `.github/`, restyled to the dark palette; a
  dynamic-array walkthrough and claim corrections in the README; and encoding-safe
  AFE diagnostics.

### The 20 August pass, previously headed v3.1.0

- **Every worked example now starts on 1 July 2026**, the start of FY27. The demo inputs
  on 141 cells moved forward, each sheet shifted by whole months so the relationships
  between its dates are the ones they always were. Where an example's documented result
  depends on the dates rather than the arithmetic, the shift is an exact multiple of the
  recurrence: `CountDOWλ` moves from 22/3/2012 to 10/4/2012 and from 23/7/2026 to 11/8/2026 and still
  answers 3. The help text carries the new dates too, rewritten to the same character
  count so the columns in all 130 help blocks stay aligned.

  The one date deliberately left behind is 30/06/2026 on the Australian tax sheet. It is
  there to sit beside 01/07/2026 and show FY2026 turning into FY2027, so moving it would
  delete the thing it demonstrates.

- **The workbook is styled to a dark purple palette**, applied as one deliberate system: purple `#5C2D91` as the single accent, near-black
  `#04001F` and a warm grey for everything else. The legacy accents inherited from
  the earlier workbook are gone: 2 greens, 2 blues and a maroon in the help blocks fold into the
  brand purple, and the mint, yellow and pink cell fills fold into the neutral greys.
  Thirteen font colours become 8. `assets/ozzit.svg` moves off its teal to match.

- **The workbook no longer carries a copy of my filesystem.** Saving through Excel adds
  parts that have no business in a distributed workbook: 50 `printerSettings` binaries
  pinned to whatever printer was installed, an `x15ac:absPath` recording the directory the
  file was last saved from, and always-calculate flags on 83 cells that compute nothing
  volatile. All 3 are stripped, along with 5 worksheet relationship parts left
  empty once the printer settings went. The zip is rebuilt deterministically, so 2
  builds of the same content produce the same bytes, and the part count is back to the
  211 this workbook shipped with.

  Net size was 443,284 bytes at that point against 438,263 before, 1.1% larger: the
  styling additions cost slightly more than the stripped parts saved. Against the copy
  in circulation that was last saved through Excel, which carried all of the above, it
  was 13.6% smaller. The zip-writer fix below and the later help edits bring the
  workbook in the v3.1.0 tag to 439,008 bytes; the uploaded release asset is 439,056
  bytes. This entry first gave 440,590 bytes, which matches neither file and whose
  provenance has not been established.

- **`RangeToDAλ`, `RangeToDAEλ` and `RangeToDAUλ` keep OFFSET, on purpose.** OFFSET is
  volatile and replacing it looked like the obvious speed win, but INDEX cannot do what
  these functions do. Their whole point is to grow a reference past the cell you hand
  them, and `INDEX(A1,12,1)` on a one-cell reference is `#REF!`, verified in Excel rather
  than assumed. There is no non-volatile way to expand a reference, so the volatility
  stays and the functions keep working.

  The measurement that prompted this is worth recording: a full rebuild of all 1,129
  formulas takes 0.21s, and a volatile-only recalculation takes under 2ms. There was no
  performance problem to fix.

- `tools/sanitise_workbook.py` removes what any Excel save adds (printer settings, the
  recorded save path, stray always-calculate flags, empty worksheet rels) and rewrites the
  archive deterministically. The pipeline's own `refresh_cache.py` already stripped its
  share after every refresh; the sanitiser covers every save that is not the pipeline's,
  so a workbook touched by hand no longer fails `verify_workbook.py` on `x15ac:absPath`
  the next time it is committed.

- **The clean-up has one implementation and a regression suite.** `refresh_cache.py` now
  calls the same sanitiser as a manual save instead of carrying a smaller, second copy of
  the XML surgery. CI regression tests cover no-op byte identity, deterministic output,
  printer settings, cache-refresh delegation, atomic replacement failure, local-path and
  XML-parser guards, LAMBDA signatures without top-level `LET`, and unexpected source
  modules. The replacement is genuinely atomic on Windows as well as POSIX: it writes a
  sibling temporary archive, calls `os.replace`, and removes the temporary file if
  replacement fails.

- **The shipped archive is 3,894 bytes smaller without changing any part payload.** The old
  writer handed `ZipInfo` objects to `writestr`, which silently ignored the `ZipFile`'s
  level-9 setting. The canonical writer sets the level on every entry, fixes host-dependent
  zip metadata, and verifies byte stability on a second run. All 211 OOXML part payloads
  are byte-identical to the previous workbook.

- **CI now checks the published index and the workbook's executable-part inventory.** A
  fabricated module or description in `functions.csv` used to pass because only the
  migration column was verified; all 130 rows are now re-derived from `src/` and the
  workbook. A workbook with an injected `vbaProject.bin` also used to pass; macros,
  ActiveX, OLE embeddings and external-link parts are now rejected explicitly.

- **The workflow's third-party actions are pinned to full commit SHAs.** Dependabot checks
  those pins weekly, so supply-chain integrity does not trade away updates. Repository-wide
  LF normalisation and explicit ignores for Ruff and Superpowers scratch data also stop a
  maintainer's Git configuration or local tools from creating whole-file or accidental
  public diffs.

- **The final legacy palette and copy defects are gone.** The mint formula highlights on
  109 cells become pale lavender `#DED9E8`; the 44 visible function straplines move from
  sub-AA `#808080` to the existing `#6E6862` neutral; 23 real date cells stop using the
  reader's locale-dependent short-date format; and 8 copied or missing A2 descriptions
  now state what their sheets demonstrate. `tools/polish_workbook.py` makes the pass
  reproducible and idempotent, with an executable presentation contract in CI.

- **The AFE authoring view now carries the same library the workbook calculates.** Four
  modules in the Advanced Formula Environment store still said 19 August 2026 after the
  shipped names and `src/` moved to 20 Aug; 6 stale strings are synchronised. A new
  gate requires all 5 AFE-compatible modules to equal `src/` and keeps recursive Debt
  out, matching the documented import path.

- **The deterministic postbuild passes are now tracked, idempotent tools.** The FY27
  help-text swaps and the palette pass that produced v3.1.0 live in `tools/postbuild/`,
  each with asserted hit counts and a byte no-op on the current workbook, covered by the
  CI test suite. The COM date shift is deliberately not ported: it is Excel-state-dependent
  and cannot be reproduced byte-for-byte, which ATTRIBUTION.md now says plainly. One dead
  bold font entry (Aptos Narrow, pre-palette colour) and the TOC's rich-text `Totals` run,
  both of which the original restyle missed, are folded into the palette by the new pass.

## v3.0.0, 19 August 2026, the library is now Ozzit

- **Every function's prefix changes from `nb.` to `oz.`, and the library is renamed from
  Nabla to Ozzit.** Nabla sits one edit from an acronym nobody wants beside their name on
  a public repository, which is reason enough on its own. It was also a poor description:
  the nabla operator means a gradient, and there is no calculus anywhere in this library.
  Ozzit says what the library is instead, which is Australian.

  This breaks every formula written against `nb.`. The break is deliberate and it is taken
  now rather than later, while the repository has no dependants to strand.

  Nothing else changes. The bare names are untouched, so `nb.Amortiseλ` becomes
  `oz.Amortiseλ` and `nb.SumRowsUλ` becomes `oz.SumRowsUλ`: the migration is a
  3-character find and replace, and no argument, result or rounding moves with it. The
  259 assertions in the Excel self-test answer exactly what they answered before.

  The rename is length-preserving throughout, because the help block every function
  carries is aligned in columns: `Nabla` and `Ozzit` are both 5 characters, `nb.` and
  `oz.` both 3, and the bare `nb` the help text names in prose is 2, like `oz`.
  `tools/rebrand_to_ozzit.py` asserts that property on every string it rewrites rather
  than trusting it, so not one of the 130 help blocks needed re-aligning.

  What the rename does not touch is the record of what earlier releases shipped.
  `tools/released-names-v1.2.6.txt` and the `previous_name` column of `functions.csv`
  still read `nabla.d.Aboutλ` and the rest, because somebody migrating off an older
  workbook has to be able to look up a name that existed rather than one that never did.
  The older entries in this file are left alone for the same reason.

- `nabla.xlsx` is now `ozzit.xlsx`, and `assets/nabla.svg` is now `assets/ozzit.svg`
  carrying a new mark. The old one drew the nabla operator, which the library never
  implemented.

- `tools/transform_from_earlier.py` now names the earlier functions `ozzit.*` on the way
  through and lands them in `oz.`, so a rebuild from Ryan Duguid's earlier workbook produces this
  release rather than the previous one.

- The version stamp each function carries reads 19 August 2026, as does the README.

## v2.6.0, 19 August 2026, any period length

- **`nb.Amortiseλ` returned `#DIV/0!` on every timeline shorter than a month.** It reads
  the period length off the timeline's first 2 dates and rounds it to whole months, which
  is nought for anything under about a fortnight, and the next 2 lines divide by it.
  Daily, weekly and fortnightly timelines all failed.

  The schedule is solved monthly whatever the timeline, because the function's own
  description says the payments are monthly, and only then folded into the timeline's
  periods. Flooring the count at one month is not enough on its own: the folded block is
  laid down one period at a time, so a weekly timeline would date month 2 a week after
  month one and report a year of interest inside a quarter. Each month's figures now go in
  the one period that contains that month's start, and the periods between hold nothing,
  which is what `nb.Depreciateλ` has always done on the same timelines. The 2 balance
  rows are dated the same way rather than divided, because they are balances.

  A 12-month loan drawn on 1 January 2026 now reports the same money on a weekly, a
  fortnightly and a daily timeline as it does on a monthly one, to the cent, and puts the
  first month in period one and the second in the week that holds 1 February rather than
  the week after the first.

  Two details are worth stating because the obvious versions of both are wrong. The by-date
  path runs whenever the period is under 28 days, not whenever the period rounds to nought
  months: no month is shorter than 28 days, and a period of 16 to 27 days is no whole number
  of months either but used to round to one and be laid out as though it were a month long.
  And a period ends where the next one opens, rather than a fixed number of days after it
  opens, so a timeline whose periods are not all the same length still counts every month
  once. Only the last period has no successor to ask, and it runs on as far as the period
  before it did. Whole-month timelines are untouched and answer exactly what
  they answered before, 6-monthly ones included: 2- and 6-month intervals were never
  affected, measured in Excel, because the schedule arithmetic is generic in the count.
  `PpY` divided 12 by that count, nothing read it, and it is gone.

- **`nb.Depreciateλ` dropped the last period of any timeline shorter than a month.** Every
  period but the last takes its end date from the next period's start. The last has no
  successor and was given `EDATE(` its own start`, MpP) - 1`, which at nought months is the
  day *before* it opens, so nothing could fall inside it. Forty-eight weekly periods from
  1 January 2026 reported **1,833.37** of a 2,000.00 year: December went missing outright,
  while 49 weekly periods and 12 monthly ones both reported 2,000.00. The last
  period now ends one period on from its own start, counted in months where the timeline is
  monthly or longer and in days where it is shorter.

  Nothing else about it was broken. The published source carried 2 `SWITCH` lookups that
  listed only monthly, quarterly and yearly and returned `#N/A` for anything else, and this
  changelog has twice named them as a reason the function fails on other intervals. That
  was wrong, and Excel says so: each is read by exactly one binding, nothing reads those
  2 bindings, and Excel never evaluates them. Two-, 4- and 6-month timelines have
  always returned correct schedules. All 4 bindings are deleted rather than generalised,
  and the parameter table no longer names 3 intervals as though they were the only ones.

- **`nb.Depreciateλ` stopped responding when a life in years was not a life.** Its
  arguments read `InitialValues`, `InServiceDates`, `LifeInYears`, `Timeline`. Transposing
  the middle 2 puts a date serial where the life belongs, and 1 January 2026 is 46,023,
  so the function is asked for a schedule 552,276 months long and Excel stops answering
  rather than erroring. It now checks that every life is a number over 0 and no more than
  100 and returns a message naming the argument order, and clamps the life it uses as well
  as reporting it, so the arrays are never built. A life of 100 years still works; 101, 0,
  a date and a word are all refused. A life that arrives as text rather than as a number
  still works, because Excel coerced it before and refusing it now would be a regression:
  the check reads the value rather than the type.

- **`nb.Allocateλ` rebuilt its whole answer on every pass.** It accumulated with `HSTACK`
  inside a `REDUCE`, so each new group copied everything already built and the work was
  quadratic in the number of amounts. It is quick at any sane input, and it is what turned
  the transposed call above from an error into a workbook that stops responding: 46,023
  amounts spread over 552,276 months is of the order of 10^10 element copies. The answer is
  a closed form, so the row is sized once and each column computed from its own index.

  Every published result is unchanged to the digit, the deliberate last-column adjustment
  included: it is still the amount less the `SUM` of the same array of equal parts, in the
  same order, so even the floating-point residue is identical. The demonstration sheets
  prove it, since `nb.Depreciateλ` allocates through this function on every one of them and
  not one depreciation figure moved.

- **`nb.InterestLRVλ` understated the interest in the period a debt is retired.** It solves
  for the interest on the average balance over a period, taking the principal repayment as
  the cash available for debt service less that interest. Nobody repays more than they owe,
  and its caller says so: `nb.DebtSculptVariableLRVλ` caps the payment at the principal.
  This function did not, so wherever the cap binds it solved a repayment larger than the
  debt, put the average balance below half the opening balance, and reported too little
  interest. On 1,000 at 5% a period with 1,200 of cash it returned **20.51** where the
  balance runs from 1,000 to nil and the interest is **25.00**. The repayment is now capped
  inside the iteration, both where it is assumed and where it is solved.

  It converges faster, not slower: once the cap binds, the assumed and solved repayments
  are both the principal and the first pass is the last. The published example is nowhere
  near the cap and still prints 222.90. No balance anywhere moves, because a closing
  balance is the principal less the payment and never read the interest, which is exactly
  why the 6 balance identities in the self-test could not see this.

- **Two help-text misspellings, the last of their kind.** `nb.TimelinePositionλ`'s
  parameter table spelt the word the function is named after 'timline', which v2.5.0
  fixed in `nb.TimelineOffsetλ` and named as still outstanding here. `nb.LabelDepreciateλ`'s
  said 'teh'.

- **A licence, for the parts of this repository that can carry one.** [LICENCE](https://github.com/ryanduguid/Ozzit/blob/v2.6.0/LICENCE) is
  MIT and covers `tools/`, `.github/`, the Markdown files and `assets/`. It does not extend
  to `nabla.xlsx`, `src/` or `functions.csv`, which were carved out at the time. v3.2.0
  removed the carve-out; MIT now covers the whole repository. v3.0.0 and v3.1.0 still
  recorded it, in `LICENCE` and `ATTRIBUTION.md` respectively.

  `ATTRIBUTION.md` now also records the build input. The earlier workbook is not in this
  repository and cannot be, so it names the file's size, its sha256 and its part count,
  which is enough to tell a rebuild from the same input apart from a rebuild from a
  different one.

- `tools/excel_selftest.ps1` goes from 197 assertions to 259, and waits for Excel to finish
  calculating before reading them. It did not: it asked for the answers immediately after
  ordering a full rebuild, and a range Excel is still calculating hands back a null rather
  than a partial answer. With the lighter assertion set that never lost the race. The new
  ones are heavy enough to lose it, and the failure looks like a crash in the harness
  rather than a slow workbook, so it now waits and says so if the answers never arrive.

  Twenty-eight cells changed across the whole workbook, all of them text, all on the 4
  sheets that display the help of the functions above. No numeric cell anywhere differs
  from v2.5.0.

- A note for whoever adds a line of help next: a function's help spills down its own
  demonstration sheet, and the sheets are laid out with between nought and 7 free rows
  underneath. `nb.Amortiseλ` has one. Two added rows blocked its spill and the whole help
  block came back an error, which `tools/verify_cache.py` caught and the self-test's
  error-cell scan would have caught too.

## v2.5.0, 19 August 2026, an example that runs

- **`nb.TimelineOffsetλ`'s worked example could not be run as printed.** The call was
  missing the 2 closing brackets that finish `EDATE` and the function call itself, so
  copying the one line a reader is meant to copy got a syntax error rather than an answer.
  The Result column beside it was empty, where every other example in the library prints
  what it returns, which is how the missing brackets went unseen: there was no answer to
  disagree with. The earlier workbook wrote it against 2/15/2022 and a timeline starting 1/1/2023, and
  the date sweep moved both forward 2 years with everything else, which still left the
  example 2 years behind the 1 January 2026 timeline the demonstration sheet builds.

  It is now 2 rows against that same timeline, one date inside it and one before it,
  because a date falling before a model's timeline is what the function's own discussion
  comment is written for. `tools/excel_selftest.ps1` runs both and holds them to the
  printed results, 1 and -11, so the example cannot drift from what it claims again. The
  parameter table above it also spelt 'timline', which is now the word the function is
  named after.

  Five cells changed, all of them on the sheet that displays this function's own help. No
  other sheet, no formula and no defined name's behaviour differs from v2.4.0.
  `nb.TimelinePositionλ`'s parameter table carries the same 'timline' spelling and is
  untouched.

## v2.4.0, 19 August 2026, period starts that exist

- **`nb.PeriodStartλ` returned a date that is not a period start whenever the anchor is a
  month end.** It walked the calendar to the period's month, rebuilt the date with the
  anchor's day of the month, and corrected whatever overflowed by exactly one day. Anchored
  on 31 January, monthly, that asks for 31 February: Excel reads it as 3 March, one day back
  off it is 2 March, and 2 March is in neither the right month nor on any period boundary.
  28 February, which is where that period does start, was unreachable.

  A schedule anchored on a month end is what `EDATE` describes: the anchor's day of the
  month where the target month has one, the month's own end where it does not, so 31 January
  monthly runs 31 Jan, 28 Feb, 31 Mar. The procedure now counts the whole periods from the
  anchor to the date of interest and steps the anchor on by that many, then steps back one
  period where a truncated quotient overshoots.

  Measured against that schedule over 9,900 cases, being 11 anchors by 5 period
  lengths by 180 dates at 13-day steps from January 2024, the old procedure was wrong 169
  times. Every one had an anchor on the 29th, 30th or 31st, 29 February included; anchors on
  the 1st, 15th and 28th were already right and answer exactly as before.
  `("31/1/2026", 1, "5/3/2026")` gave 2 March 2026 and now gives 28 February 2026.

  The new procedure compares 2 dates rather than taking months and days out of them, and
  Excel orders every number before any text, so a date written as text would never compare
  as a date. Both date arguments are converted first, the same way the Dates module's
  functions do it, and `tools/verify_sources.py` already fails a conversion that is bound
  and never read.

- **`nb.TimelineOffsetλ` divided by zero on every daily, weekly and fortnightly timeline.**
  It reads the interval off the timeline's first 2 dates and rounds it to whole months,
  which is zero for anything shorter than about a fortnight, and the next line divides by
  it. Every such call returned `#DIV/0!`.

  A sub-monthly period is a fixed number of days, which is what makes it easy: the offset is
  now the day difference floored by that count, so a date 20 days into a weekly timeline is
  in period 2 and one 3 days before it starts is in period -1. The month path is
  untouched and answers exactly what it answered before on monthly, quarterly and yearly
  timelines, month-end anchored ones included, over 200 dates at 11-day steps.

  This does not make `nb.Amortiseλ` work on a sub-monthly timeline. It calls
  `nb.TimelineOffsetλ` on whatever timeline it is handed, so it did inherit this failure,
  but it rounds the same interval to months itself and then divides 12 by it, so a
  weekly timeline still fails there on its own arithmetic. `nb.Depreciateλ` holds a third
  copy of the rounding and turns nought months into `#N/A`. Neither is changed here.

`tools/excel_selftest.ps1` now runs 195 assertions rather than 152. Of the 43 new ones, 19
compare `nb.PeriodStartλ` against an `EDATE` schedule written out in the test rather than
borrowed from the function, and 4 hold `nb.TimelineOffsetλ`'s month path to the same
comparison, so a future change to either cannot quietly redefine what a period start is.

Only `xl/workbook.xml` and the formula-environment store changed. No worksheet part differs
from v2.3.0 and all 20,221 cached values are identical: the sheet that demonstrates
`nb.TimelineOffsetλ` uses a monthly timeline, and no sheet calls `nb.PeriodStartλ`.

## v2.3.0, 19 August 2026, a file that agrees with itself

Two things this release does that no earlier one could. The workbook now holds the numbers
its own formulas produce, rather than whatever the build last left in it: 3,193 cached
cells across 43 of the 50 sheets were stale, and Excel hid every one of them by
recalculating on open. And it no longer carries a path off the machine that built it,
which every release since v1.2.0 has published.

The rest came from a full audit: 13 readers across the build, the gates, the
workbook, the LAMBDA sources, the prose and the CI, each finding put to a second pass that
tried to refute it. Two functions were comparing a raw date against a converted one, a
worked example called a different function, `functions.csv` disagreed with the workbook it
is generated from, and 9 comment banners named or described the wrong function.

Two gates are new or widened as a result, and one stopped asking for something that is no
longer true.

- **Every release since v1.2.0 published a path off the build machine.** Excel stamps
  `xl/workbook.xml` with the directory a file was last saved from, so `nabla.xlsx` carried
  `C:\Users\<account>\Downloads\` and nothing in the pipeline knew the field
  existed. On this machine the
  account renders as a placeholder, so no name went out, but the same field built anywhere
  else carries the account name into a public artefact. The build strips it, the refresh
  strips it again because Excel puts it back on every save, and it joins the banned tokens
  so CI fails rather than trusting either step to have run.

- **Two more functions compared a raw date against a converted one,** the defect their
  non-ByItems siblings had until v2.2.0. The check added then could not see these 2: each
  does read its conversion, but only to pass it to the recursive call, so the first row of
  the result came from the raw argument and every row below it from the converted one, off
  the same call. Given period bounds written as text, `nb.ScheduleValuesByItemsλ` returned
  0 where the answer is 100, and `nb.ScheduleRatesByItemsλ` returned the 20 January rate
  where the 1 January rate applies. Both now match their real-date answers exactly.

- **`nb.DebtSculptVariableLRVλ`'s worked example called its sibling** and was missing its
  closing bracket, so the one line a reader copies ran the other schedule, which after
  v2.2.0 no longer means the same thing. `tools/verify_signatures.py` was added in v2.1.0
  to catch exactly this and structurally could not: it skipped the text on the `EXAMPLES`
  row itself and read only the rows below, which left **43 of the 119 example blocks
  unread**, including every function that puts its example on the label row. It now reads
  all 119, and against v2.2.0 it names this defect by function.

- **`functions.csv` disagreed with the workbook it is generated from.** `nb.Depreciateλ`
  published a signature cut off mid-parameter list with a bracket left open, because its
  help wraps onto a second row and the exporter read only the first. 31 descriptions
  carried `_x000a_`, the raw OOXML escape for a line break out of a Name Manager comment,
  and 2 began with the help table's column delimiter. All fixed at the source, and
  `tools/verify_previous_names.py` now checks the 2 columns nothing checked: brackets
  balance, no raw escapes, no leading delimiter, nothing empty.

- **`docProps/app.xml` described a 49-sheet workbook that has 50.** The build registered
  the Australian tax worksheet in the content types, the relationships, the workbook, the
  contents table and its table range, and not in the file-properties list, which is what a
  reader's properties dialogue and any tool that trusts it will show. The build now lists
  it, and `tools/verify_workbook.py` compares that list against the real sheets in order.

- **`ATTRIBUTION.md` still called the depreciation helpers ATO methods.** v2.1.0 removed
  that claim from the function help, the method codes, the Data Validation sheet, the
  Australian tax worksheet and the README, and missed the one file that describes the
  provenance to a stranger.

- **Nine comment banners named or described the wrong function.** Every function is
  introduced by a comment naming it and saying what it does. They are stripped before
  anything reaches the workbook, so no part of the build and no gate has ever read them,
  and they are the one piece of the published source that drifted with nothing watching.
  Three misnamed their function: `→SumContainsλ` with the help table's arrow on it,
  `InterestCoverateRatioλ` and `PriceToCashsRatioλ`. Six described a different one:
  `CountColsλ` and `CountAColsλ` in both modules said 'row' where they count columns, and
  `IsInListλ` in both said it tests whether a value falls between two limits. Each is
  anchored to the name above it, because the same wording is correct above `CountRowsλ`
  and above `IsBetweenλ`.

- **`nb.MaxColsλ` told the reader it returns the minimum,** copied from `nb.MinColsλ` and
  never changed, in both the Essentials and Utilities copies. `nb.CountColsλ` published its
  signature as `CountColsλ( Array,)`, with an empty second argument in it.

  The last 3 entries came from an outside review, checked one by one against the
  source. Six of its 9 banner claims landed on wording that is correct where it sits, so
  only the 3 it named plus the 6 that are genuinely wrong were changed.

- **The workbook now ships the numbers its own formulas produce.** An `.xlsx` stores 2
  things for every calculated cell, the formula and the answer Excel last got from it, and
  nothing keeps them in step. The build edits the workbook as XML and has no formula
  engine, so every cell downstream of a value it changes keeps the answer it had before.
  Shifting the sample dates forward 2 years left **3,193 cached cells across 43 of the 50
  sheets** holding numbers their own formulas no longer produce. `nb.IsOccurrenceDateλ`
  alone accounted for 978 of them.

  Nobody ever saw one. Excel recalculates on open and replaces the lot, which is precisely
  what made this worth finding: the file could be wrong in a way only a second tool could
  see, and everything that reads an `.xlsx` without a formula engine, from a diff to a
  converter to a web preview, reads the cached answer. It is the same defect as the 5
  saved `#VALUE!` cells fixed in v2.2.0, 3 orders of magnitude wider.

  `tools/refresh_cache.py` recalculates the workbook in Excel and saves it, then clears the
  always-calculate flags Excel puts back. `fullCalcOnLoad` comes off with them: that flag
  exists to force a recalculation past stale values, and there are none left. The workbook
  now opens reading correctly without recalculating, so Excel no longer asks to save a file
  the reader never edited.

  Nothing about the functions changes. Measured against the build's own output: **all 4,506
  worksheet formula cells byte-identical, all 130 defined names byte-identical, the
  Advanced Formula Environment store byte-identical.** The file grows by 247 bytes, from
  435,267 to 435,514. Excel's own save is 75 KB larger, because a recalculated value is
  longer than the stale integer it replaces and Excel adds a calculation chain, but the
  refresh rewrites the archive afterwards and compresses it harder than Excel does, which
  gives all of that back.

### Added

- `tools/verify_cache.py`, a sixth gate and the second that needs Excel. It opens the
  workbook, recalculates, and compares every one of the 20,221 cached values against what
  the formula produces. Run against the previous build it reports all 3,193 by sheet, row
  and column. It refuses to pass on fewer than 15,000 comparisons, so a run that silently
  read almost nothing fails rather than reporting success.
- `tools/refresh_cache.ps1` and `tools/dump_values.ps1`, the 2 Excel steps the pair above
  drive. Both fold in a lesson that cost real time: `CalculationState` comes back over COM
  as the name `xlDone` rather than as `0`, so the obvious test against `0` is true forever
  and a wait built on it never ends early.

### Changed

- CI stopped installing `openpyxl`, which nothing has ever imported: the build is
  deliberately pure zip and XML surgery, and the dependency was installed on every run to
  be ignored. The workflow now also cancels a run its own successor supersedes, and asks
  for read-only access to the repository rather than the default write scope.
- `tools/verify_cache.py` fails when a sheet holding cached values contributes no
  comparisons at all. A floor on the total is not enough on its own: one sheet dropping out
  of the dump would still leave twenty thousand comparisons and look like a pass.
- `tools/verify_workbook.py` no longer demands `fullCalcOnLoad`. There are 2 honest ways
  for a reader to see the right numbers, and that flag is only one of them. It now fails
  when a workbook has neither `fullCalcOnLoad` nor the calculation chain Excel leaves
  behind when it saves, which is the case where the file would open showing whatever the
  build last left in it.


- **`nb.DebtSculptVariableLRVλ` added each period's interest back into a balance the same
  period's cash had already paid.** It worked out the payment as the debt service less the
  interest, which is only right if the interest is paid, and then set the closing balance to
  the principal plus the interest less the payment, which is only right if it is not. Both
  lines were there, so every closing balance carried one period's interest too much and the
  error compounded into the next opening balance.

  On 1,000 of debt at 6% with CFADS of 300 and a DSCR of 1.2 over 5 periods, it repaid
  1,078.60 of a 1,000 loan and still reported 92.80 outstanding. The cash paid was 1,250
  against 1,171.40 actually owed; the 78.60 overpaid plus the 92.80 still owing came to
  171.40, which is the whole interest charge counted a second time.

  The payment is the principal repayment, so it is now capped at the principal rather than
  at the principal less the interest, and it comes off the balance rather than being added
  to it. A negative repayment needs no special case: when the cash cannot cover the
  interest, subtracting a negative capitalises the shortfall, which is what should happen.
  The same schedule now repays exactly 1,000 and closes at 0. With no cash at all the debt
  grows by one period of interest rather than 2, and 1,500 of cash against 1,000 of debt
  clears it in one period rather than leaving 30.93 behind.

- **Two sculpting functions told the reader to label the wrong row.** `nb.DebtSculptFixedλ`
  and `nb.DebtSculptVariableλ` both suggest 'Principal repayments' for their third row,
  which holds the whole debt service: on the figures above that row reads 250 where the
  principal repaid is 190. Their arithmetic was never wrong, only the label, which now reads
  'Debt service (interest and principal)'. `nb.DebtSculptVariableLRVλ` keeps the original
  label, because with the fix above its third row really is the principal repayment.

- **The debt module had never had a numeric check of any kind,** which is how this shipped
  from v1.2.0 to v2.2.0. `tools/excel_selftest.ps1` now runs 152 assertions rather than 138.
  The 14 new ones are balance identities rather than expected figures, so a schedule
  that satisfies them cannot be double-counting whatever the inputs: repayments retire the
  principal exactly, closing equals opening less repayment, each opening is the previous
  closing, the cash used never exceeds CFADS over DSCR, the balance never goes negative, and
  the same roll-forward holds for the 2 functions that pay the whole debt service. Run
  against v2.2.0, 7 of the fourteen fail, and they report the figures above by name.

  Not fixed, and worth knowing before relying on the final period of a sculpted schedule:
  `nb.InterestLRVλ` computes interest on the average balance over the period, but it is not
  told about the repayment cap, so in the one period where the cap binds it still assumes
  the larger uncapped repayment and understates the interest. In the 5-period schedule
  above that is 0.97 in the final period against 4.22; with 1,500 of cash against 1,000 of
  debt it is 15.46 against 30.00. The balance is right either way, because the repayment is
  capped at the principal.

  The 5 debt functions also remain absent from the workbook's embedded Advanced Formula
  Environment store, so the workbook still cannot be rebuilt from that store alone. They are
  the only self-recursive functions in the library, each calling itself by name, and an
  imported module takes its prefix from its container, so the recursion would call a name
  that does not exist there. The earlier workbook leaves the same 5 out for the same reason. `src/`
  carries all 130 and `tools/verify_sources.py` checks all 130 on every push.

## v2.2.0, 18 August 2026, counting the way the help counts

v2.1.0 listed what it knew was still wrong and left it, because each of these changes
moves results for anyone already relying on them. This release makes them right.

`nb.Periodsλ` now counts the way its own 4 examples count, which returns one more
period wherever an end date falls part way through one. `nb.ScheduleValuesλ` and
`nb.ScheduleRatesλ` now read the date conversions they were computing and throwing away,
so both answer correctly when given dates written as text. Nothing is renamed, and
formulas written against v2.1.0 keep working. Across all 20,813 recalculated cells in the
workbook, 4 moved, all 4 on the Periods demonstration sheet.

- **`nb.Periodsλ` returned one period fewer than its own examples claim.** It counted whole
  intervals, which is what `DATEDIF` returns, while every one of its 4 worked examples
  counts the period starts crossed between the 2 dates. Its description says as much: it
  lists 'End Date is inclusive' as one of its differences from `DATEDIF`, and then the
  procedure called `DATEDIF`. From 31 March to 15 May is one whole month and 2 month
  starts, and the help says 2. It now counts ordinals, the same way for all 5 intervals,
  so a part period at the end counts once and a whole one does not count twice.

  `D` is unchanged, because a day ordinal is the serial number itself. `W` follows
  `nb.PeriodLabelλ`'s own week numbering, which restarts each 1 January and so labels every
  year with 53 weeks, the last of them one or two days long. That is what makes the help's
  fourth example -53 rather than the 52 whole weeks its 2 dates are apart. All 4
  examples now hold: 2, -2, -12 and -53.

  This changes results. Anything measured in months, quarters, weeks or years returns one
  more than it did wherever the end date falls part way through a period, which is most of
  the time. The 2 demonstration cells that move are the quarters row, 4 to 5, and the
  weeks row, 52 to 53. If you were relying on whole-interval counts, `DATEDIF` is still
  there and still does that.

  The third example was also the one line in this help that could not be copied: it passed
  4 arguments to a function that takes 3. The `-12` it claims is right without the
  fourth.

- **Four more functions threw away their date conversions,** the defect `nb.OverLapDaysλ`
  carried until v2.1.0. Two of them gave wrong answers for it:

  - `nb.ScheduleValuesλ` compared text period starts against converted effective dates, so
    nothing ever fell inside a period. It returned 0 where it should return 100.
  - `nb.ScheduleRatesλ` looked up text dates in a text array, so `XLOOKUP` matched them in
    dictionary order. Asked for the rate in force on `"5/1/2026"` against starts of
    `"1/1/2026"` and `"10/1/2026"`, it returned the January 10 rate, because `"5/1/2026"`
    sorts after `"10/1/2026"` as text.
  - `nb.PeriodLabelλ` and `nb.Timelineλ` were saved by Excel: both feed the date straight
    into `TEXT`, `YEAR`, `EDATE` or `SEQUENCE`, all of which coerce a text date themselves.
    Checked against every case tried, they returned the right answer before and after. The
    fix is a guard, not a repair.

- **The workbook stopped shipping cached errors it does not reproduce.** Five cells on the
  Periods demonstration sheet were saved holding `#VALUE!`. They come from the earlier
  workbook, which carries 65 such cells, and they have been in every tagged release from
  v1.2.0 on. Excel replaces them with the right answers as soon as the file opens, so no
  reader ever saw them and no recalculation reproduces them, but a file that disagrees with
  itself is a file nobody can check. They now hold the answers the formula gives. One
  cached error is left, `#NAME?` on the Essentials About sheet, which resolves on open the
  same way; its cell holds a spilled table rather than a number, so it needs the table
  built rather than a value written.

### Added

- `tools/verify_sources.py` now requires that a function which converts a date argument
  goes on to read the conversion. It is the check that would have caught all 5 of these,
  and it could not be added before they were fixed, because it fails on them. Run against
  v2.1.0 it names all 6 bindings and the function each belongs to. A general unused-value
  check would need a real parser and would report a great deal more; this one asks a
  narrower question and gets a clean answer.

## v2.1.0, 18 August 2026, functions that do what they say

v2.0.0 renamed every function. This one fixes what 3 of them compute, and stops 2
more from claiming to be something they are not.

Nothing is renamed, so formulas written against v2.0.0 keep working. Three functions do
return different numbers, and only for the inputs they were handling wrongly: dates passed
as text to `nb.OverLapDaysλ`, a start date after the end date in `nb.Periodsλ`, and
`No_Switch` set to `TRUE` in `nb.VDBλ`.

- **`nb.OverLapDaysλ` compared its dates as text.** It converts all 4 arguments, so that
  a date written as text becomes a serial number, and then compared the raw arguments
  anyway. The 4 conversions were never read. Two text dates therefore compared as
  strings, which ranks `"7/1/2025"` after `"17/1/2025"`, so the function picked the wrong
  start and end and the subtraction that follows coerced them back to dates. Its own third
  example claimed 12 shared days for 2 January 2025 periods that share 2. The comparison
  now reads the converted values and the example says 2. Numbers
  and real dates are unaffected, because converting one returns it unchanged, which is why
  the rental schedule on the function's own demonstration sheet was right all along.
- **`nb.Periodsλ` could not return a negative.** Its description promises "Returns negative
  values if Date1 is after Date2" and 2 of its 4 examples show one, but the difference
  was floored at 1 before `SIGN` saw it, so the sign was always `+1`.
  `=nb.Periodsλ("15/5/2025", "31/3/2025")` returned 1 where it should return -1. The sign
  now comes from the difference itself. Equal dates give a sign of 0 rather than 1, which
  changes nothing: the interval count is 0 either way.
- **`nb.VDBλ` ignored its `No_Switch` argument.** It declares the argument and defaults it
  to `FALSE`, then called Excel's `VDB` without it, so passing `TRUE` did nothing. Its help
  demonstrates the function with `No_Switch` set to `TRUE` and printed the `FALSE` answer,
  which is why nothing looked wrong. `=nb.VDBλ(1000, 100, 5, 1.5, TRUE)` now gives 300.00,
  210.00, 147.00, 102.90 and 72.03, against the 121.50, 121.50 tail that switching to
  straight line produces. Calls that omit the argument are unaffected, including
  `nb.Depreciateλ`'s `VDB` method, which never passed one.

  All 3 came from the same external audit of v1.2.6, and each was confirmed in Excel
  before it was fixed. Two of them were hidden by their own worked example, which printed
  the answer the bug produces. Every other cached value in the workbook is byte-identical
  to v2.0.0; the one cell that moved is the corrected example result on
  `nb.OverLapDaysλ`'s sheet.

  Three defects in the same functions are **not** fixed here, because each changes results
  for anyone already relying on them and none is a one-line correction. `nb.Periodsλ`
  counts complete intervals where its examples count boundaries crossed, so its forward
  example returns 1 against the 2 it claims, and its `W` example 52 against 53. Its
  demonstration sheet also ships 5 cached `#VALUE!` cells, which Excel replaces with
  the right answers the moment the file opens. (This entry first said the function returns
  `#VALUE!` for range arguments. It does not; that claim came from a probe that named a
  worksheet which does not exist. The cached errors are stale, not live. Corrected the
  same day, here and in the published release notes.) And 4 more functions ignore their
  date
  conversions the way `nb.OverLapDaysλ` did: `nb.PeriodLabelλ`, `nb.ScheduleRatesλ`,
  `nb.ScheduleValuesλ` and `nb.Timelineλ`, 6 dead conversions between them, all in Dates.

- **The depreciation helpers no longer claim to be ATO methods.** `nb.DiminishingValueλ` described itself as the ATO 200% diminishing value method and `nb.PrimeCostλ` as the ATO prime cost method. Neither is one. They take a cost and an effective life and nothing else: no acquisition date, no income year, no days held, no disposal. `nb.DiminishingValueλ` also writes the entire undeducted residual off in its final period, so for a cost of 1,000 over 5 years it returns 400, 240, 144, 86.40 and 129.60, where a diminishing-balance calculation would deduct 51.84 that year and carry the rest forward. The schedules are unchanged and still useful for modelling; what changes is that they are now described as modelling schedules rather than tax calculations, in the function help, the method codes on `nb.Depreciateλ`, the Data Validation sheet, the Australian tax worksheet and the README. The worksheet now says so on its face, and the README says plainly not to use them to prepare a return.

  Raised by an external audit of v1.2.6. Its arithmetic checks out: the fifth-year deduction under a plain diminishing-balance calculation is 51.84, not the 129.60 residual the function returns.

- **Three worked examples called a different function than the one they document.** `nb.RollingMinλ`'s example called `nb.RollingMaxλ`, `nb.RollingSumλ`'s called `nb.RollingMinλ`, and `nb.ScheduleValuesByItemsλ`'s called `nb.ScheduleRatesByItemsλ`. The examples are the lines a reader copies, so copying one as printed ran a different function. Each claimed result was correct for the function it wrongly called, which is exactly why nothing looked wrong.
- **`nb.RollingAvgλ` claimed a result belonging to `nb.RollingSumλ`,** the same copy going the other way: its call was right and its answer, `1,3,6,9,12`, was the running total rather than the running average. Excel gives `1,1.5,2,3,4`, which is what it now says.
- **`nb.Amortiseλ`'s help pointed at a function that does not exist,** `LableAmortiseλ`, a transposition of `LabelAmortiseλ`.
- **The build's help corrections can no longer reach a live formula.** Correcting help text also refreshes any copy of that help already spilled and cached on a demonstration sheet, and that refresh was a blanket text replace across the whole worksheet. Fixing `nb.ScheduleValuesByItemsλ`'s example rewrote a real formula on a neighbouring sheet, changing which function it called and spilling `#SPILL!` across it. The Excel gate caught it before it shipped. The refresh is now confined to cached values, never formulas, and a parameter label must match a whole cell rather than appear anywhere inside one.
- **`tools/verify_signatures.py` now reads the worked examples too.** It already checked the signature and the parameter table; it now also requires that a function's examples call that function, and that every function named anywhere in a help is one the library declares. Both are pure text, so both run in CI. Run against the source before these fixes it reports all 4 defects above by name. 76 example blocks are checked.

- **v2.0.0's own release text carried 3 defects the rename left behind.** The flat-namespace substitution ran over the prose as well as the code: the README's coverage note became "all of `nb`, `nb` and `nb`" where it meant Ratios, Utilities and Debt, and this changelog named `nb.IsInListλ` twice where the second is `nb.IsInListUλ`. It also said 89 functions change prefix and nothing else; 89 is only the count that never collided, and the true figure including the 17 collision winners is 106, checked against `functions.csv`. The cell-comparison claim omitted the capitalisation of the product name from `nabla` to `Nabla` in 29 places, done in the same build. Corrected here and in the published v2.0.0 release notes.
- **`previous_name` is now pinned to a released baseline rather than to the build's own intermediate names.** The column shipped correct in v2.0.0, but it was derived from the `nabla.<module>.` names the build uses internally before it flattens them, which happen to match what v1.2.6 shipped only because nothing has been added since. The next function added would have published a previous name that no release ever carried, and the build's count check could not have caught it, because both sides of that count come from the same build. The 130 names v1.2.6 shipped are now recorded in `tools/released-names-v1.2.6.txt`, and a function whose previous name is not in that file records nothing rather than a plausible-looking guess. A baseline name that no function claims now stops the build and says which name, because a function disappearing without a forwarding address is the one thing this column exists to prevent.

### Added

- `tools/verify_previous_names.py`, a fifth gate and the fourth in CI. The build's asserts guarantee the column is right when it is generated, but the committed file is what people read, so this checks the published index against the published baseline. Exercised against 4 deliberate breakages: a fabricated previous name, a dropped function, one old name claimed twice, and 2 unrelated functions with their previous names swapped. It names the offending function in each case rather than reporting a count.

  That last case is why the check does more than count. Claiming every baseline name exactly once proves the mapping is a bijection, which is not the same as proving it is the right one: swap 2 functions' previous names and every count still balances while a reader is sent to the wrong function. The rename only ever appended to a bare name, adding a `B`, `E` or `U` tag or a module word, so each new bare name must begin with the old one. All 130 satisfy that, and a swap does not.

## v2.0.0, 18 August 2026, one namespace

**This release renames every function and breaks every formula written against v1.2.x.**
`nabla.f.Amortiseλ` is now `nb.Amortiseλ`. Models built on the old names keep working
only if they keep the old workbook, which stays available at the `v1.2.6` tag.

Six module prefixes became one. The gain is 5 fewer characters on every call and, more
to the point, autocomplete that works: typing `=nb.` narrows to this library instead of
requiring you to remember which of 6 modules a function lived in first.

Of the 130 functions, 106 change prefix and nothing else. Seventeen bare names existed in
more than one module: the fuller implementation keeps the plain name and the other 19 take
a one-letter tag, `B` for debt, `E` for essentials, `U` for utilities. The 5 About
tables take words, so `nabla.f.Aboutλ` is now `nb.AboutFinancialλ` and the bare name
`Aboutλ` is gone.

### Finding a renamed function

`functions.csv` now carries a `previous_name` column, one entry for every function, so
every old name has a documented replacement. The full table is in the release notes.

Checked against the index v1.2.6 shipped: 130 names then, 130 now, one to one, with no
name dropped and none invented.

### Also

- The `src/` round-trip has a known limitation, now documented in the README. Importing a
  module through the Advanced Formula Environment recreates its functions under the
  container's name, `Dates.CountDOWλ` rather than `nb.CountDOWλ`, because the AFE takes
  the prefix from the container. The workbook is the authority for the `nb.` names.
- `nabla.xlsx` is attached to this release as a downloadable asset, which earlier releases
  did not offer.
- The entry below for the namespace work said the tag scheme covered 23 functions. It
  covers 19; the other 4 were the About renames, counted twice.
- **`tools/verify_signatures.py` now reads the parameter tables too.** It checked the FUNCTION line and stopped there, which is why the table defects fixed in v1.2.6 had to be found by hand. The 2 are independent pieces of hand-written text, so the checks are independent: 117 signatures and 122 parameter tables, the extra 5 being the debt module's functions, which have never carried a FUNCTION line but do carry tables. A row whose label ends in `!` is an aside rather than a parameter, and the internal `DoNotUse` counter may be documented or omitted. Run against v1.2.5 it reports all 4 table divergences; against v1.2.3, 24 problems across both checks.

## v1.2.6, 18 August 2026, parameter tables that describe their own function

Every function's help repeats its parameters as a table below the signature. v1.2.4 corrected the signatures; this corrects the tables, which are a separate piece of hand-written text and had drifted on their own. Every parameter table in the library now lists exactly what its function declares.

- **`nabla.r.EquityRatioλ` documented a different function's arguments.** Its parameter table listed `OperatingIncome` and `InterestExpenses`, which belong to `InterestCoverageRatioλ`, while the function takes `ShareholdersEquity`, `TotalAssets` and `IntangibleAssets`. This is the second half of the copy that gave it the wrong name until v1.2.3: the name and the table came across together and only the name was corrected then. Its 3 real parameters had never been described at all. They are now, in the wording its neighbours already use for the same quantities.
- **`nabla.r.EquityMultiplierλ` dropped a word from its second parameter.** Its table called it `ShareholdersEquity`; the LAMBDA and the signature above it both say `TotalShareholdersEquity`. `ShareholdersEquity` is what the neighbouring `DebtToEquityRatioλ` genuinely takes, which is where the shortened name came from.
- **`IsBetweenλ` documented a parameter it does not have, and described the wrong limit.** Its parameter table called the second argument `Lo` where the LAMBDA and the signature above it both say `Low`, and the row for `Hi` read 'The lower limit that the value must be less than', copied from the row above it, so the function's own help described its upper bound as a lower one. The `Inclusive` row referred to `Lo` as well. All 3 are corrected in the Essentials and Utilities copies, which are clones of each other; the Dates module's own `IsBetweenλ` has always had both right and its wording, 'the higher limit that the value must be less than', is what the other 2 now use. Corrected in the module source, the defined name, and the demonstration sheet that had cached the old text.

## v1.2.5, 18 August 2026, a colon back where it belongs

- **`EXAMPLES       :` in 4 help tables.** The label column is written as the label, then padding, then the arrow that separates it from the second column, so every arrow lines up. Four labels put the colon after the padding instead of before it, one character wider than every other row, and since the help is built with `TRIM()` the reader saw `EXAMPLES :` with the colon adrift. It affected `IsBetweenλ` and `IsInListλ`, each in both the Essentials and Utilities modules; those 4 are clones of one another and every other `EXAMPLES` label in the library was already correct. Corrected in the module source, the defined name, and the one demonstration sheet that had cached the old label.

## v1.2.4, 18 August 2026, help you can read

### `IsInListλ` built its help sideways

`TEXTSPLIT` takes the text, then a column delimiter, then an optional row delimiter. This one supplied a single delimiter: the arrow that should have separated the 2 columns was left concatenated onto the end of the text, and the pilcrow that should have ended each row became the column delimiter. Calling `nb.IsInListλ()` for help therefore returned one row of 11 columns and spilled sideways across the sheet instead of down it, with each label and its explanation run together in a single cell. The other 125 functions that build help this way supply both delimiters; these 2 were the only ones that did not. Both copies now do, and their help returns the 11-row, 2-column table it was always written to be, read back out of Excel to confirm it.

### Help that describes its own parameters

Every function's help opens with a signature, and repeats the same parameters as a table 3 rows below. Where the 2 disagreed, the table was right every time: it matches what the LAMBDA declares. Thirteen signatures did not, and 4 of them documented a neighbouring function's arguments outright, which is how the wrong-name defect fixed in v1.2.3 got in as well. Both were the same copy: name and parameter list came across together, and only the name was corrected.

| function | its signature said | its signature says now |
|---|---|---|
| `nb.CorkScrewReversalλ` | `Opening, Flow1, ...` | `Opening, ReversalFlags, Flow1, ...` |
| `nb.Movementλ` | `BeginningValue` | `BeginningValues` |
| `nb.LabelAmortiseλ` | `[LoanNames]` alone | all 4 parameters |
| `nb.Depreciateλ` | `[Factor]` | `[Factors]` |
| `nb.DBλ` | `[Month]` | `[Months]` |
| `nb.TimelineOffsetλ` | `ArrayStart` | `Date` |
| `nb.FilterContainsλ` | `Text` | `FilterByText` |
| `nb.QuickRatioλ` | `LiquidAssets` | `QuickAssets` |
| `nb.WorkingCapitalTurnoverRatioλ` | `CostOfGoodsSold, AverageInventory` | `NetAnnualSales, WorkingCapital` |
| `nb.DSCRλ` | `Totaldebtservice` | `TotalDebtService` |
| `nb.CashFlowMarginλ` | `NetIncome` | `CashFlowFromOperatingActivities` |
| `nb.PriceToBookRatioλ` | `BookValuePerShareBvps` | `BookValuePerShare` |
| `nb.PriceToCashRatioλ` | `SalesPerShare` | `OperatingCashFlowPerShare` |

Three parameter tables disagreed with their own LAMBDA too, and were corrected the same way: `LoanAPR` and `LoanTerm` in `LabelAmortiseλ`, and `TotaldebtService` in `DSCRλ`.

`nb.IsInListλ` and `nb.IsInListUλ` were the one case where the declaration was the odd one out. It shouts `LIST`, while the signature, the parameter table and one of the function's own 2 references all write `List`. Excel resolves identifiers case-insensitively, so the parameter is renamed to match the rest of the library rather than the help being made to shout back. Both functions were exercised in Excel afterwards, including the branch that calls `ISOMITTED()` on the renamed parameter.

Each correction is applied in 3 places: the module source `src/` is exported from, the defined name Excel installs, and the help already spilled and cached on the demonstration sheets. Five sheets carried a stale copy. Every corrected signature was then read back out of a running Excel rather than trusted from the file.

### Added

- `tools/verify_signatures.py` reads every function's help signature and compares it against the LAMBDA's own declaration, character for character, since case is exactly the kind of difference that goes unnoticed. It accounts for every declaration in every module and prints the tally, and fails if it parsed too few, because a checker that reads nothing passes everything. Square brackets are ignored: the earlier workbook declares every parameter optional so a function called with no arguments can return its own help, so the declaration says nothing about which arguments a caller may omit. Run against the previous release it reports all 15 divergences. Now runs in CI.

- **`FLow1` in the corkscrew signatures.** `nb.Corkscrewλ` and `nb.CorkScrewReversalλ` both spelt their second argument `FLow1` on the FUNCTION line of their help, with a capital L. The parameter table 3 rows below spelt it `Flow1`, and so did the LAMBDA, so anyone copying the signature was copying a name the function does not have. Corrected in the module source, in the defined name, in `functions.csv`, and in the help output already cached on the demonstration sheet, which would otherwise have kept showing the typo until something forced a recalculation. Read back out of Excel afterwards, both functions now report `( Opening, Flow1, ...)`.

## 2026-08-18, later still

### One namespace: every function is now `nb.`

Six module prefixes became one. `nabla.f.Amortiseλ` is now `nb.Amortiseλ`, which is 5
fewer characters on every call and, more to the point, makes formula autocomplete useful:
typing `=nb.` narrows to this library instead of dumping 130 entries behind a prefix you
had to spell out first.

Collisions were the only real obstacle. Eighteen base names existed in more than one
module, 41 functions in total. Nothing was dropped: the fuller implementation keeps the
plain name and the other takes a one-letter tag.

- `B` for debt, `E` for essentials, `U` for utilities: `nb.AmortiseBλ`, `nb.IsBetweenEλ`,
  `nb.SumRowsUλ` and so on, 19 functions in all.
- The 5 About tables take words rather than letters, because `nb.AboutRλ` tells a
  reader nothing: `nb.AboutDatesλ`, `nb.AboutEssentialsλ`, `nb.AboutFinancialλ`,
  `nb.AboutRatiosλ`, `nb.AboutUtilitiesλ`.
- The Utilities group is a copy of Essentials; 16 of its 17 functions are byte-identical
  after normalising the namespace. They were kept, tagged, rather than merged away.

The rename is done in the build, not by editing the artefact, so it cannot drift. That
also fixed something a direct edit would have missed: the Excel Labs project store holds
the LAMBDA source as base64 UTF-16 JSON, including a `projectNames` index of all 130
functions. Patching the workbook leaves 365 stale tokens in there. Building leaves none.

Also in this release:

- The Advanced Formula Environment modules are named for what they hold (Dates,
  Essentials, Financial, Ratios, Utilities, Debt) rather than by prefix, since 6
  containers all called `nb` would collide. `src/` follows the same names.
- `functions.csv` keeps a `module` column, now filled from the group a function came from
  rather than parsed out of its name.
- `tools/verify_workbook.py` checks `nb.` tokens resolve, and the retired `nabla.<module>.`
  namespace joins the banned-token list so it cannot come back.
- Two Windows-only build bugs: the script died printing a λ to a cp1252 console, and
  `os.makedirs` raised on a bare output filename.

Verified by rebuilding from the earlier workbook and comparing every cell against the previous build:
85,647 cells, no numeric change, and the only text differences are the renamed functions,
the rewritten cover paragraph, the corrected About tables, and the product name capitalised
from `nabla` to `Nabla` in 29 places across worksheet strings, drawing callouts and the
document title.

## 2026-08-18, help that names itself

Four functions announced a neighbour's name on the first line of their own inline help, because each was written by copying that neighbour and the name was never updated. The description and parameter list underneath were always correct, so only the leading name was wrong, but calling `nabla.f.DDBλ()` for help and being told you are looking at `DBλ` is worse than no help at all.

| function | its help said | its help says now |
|---|---|---|
| `nabla.e.AvgColsλ` and `nabla.u.AvgColsλ` | `SumColsλ` | its own name |
| `nabla.f.CorkScrewReversalλ` | `Corkscrewλ` | `CorkScrewReversalλ` |
| `nabla.f.DDBλ` | `DBλ` | `DDBλ` |
| `nabla.r.EquityRatioλ` | `InterestCoverageRatioλ` | `EquityRatioλ` |

Applied to the module source and the defined name alike, so `src/` still reproduces what ships. No function in the library now names a different one in its own help. `functions.csv` picks the corrections up, since it reads its signature column from that line.

## 2026-08-18, importable sources

`src/` exists so the library can be read, diffed and loaded back into Excel. Testing that last part for the first time found that one module could not be loaded at all.

- **The 5 `nabla.debt.*` functions could not be imported.** The exporter wrote them by stripping the internal prefixes off the stored definitions, which destroyed 2 things. `_xlop.Name` marks an **optional** parameter; stripping the prefix leaves a required one, and since every one of those functions calls `ISOMITTED()` on its parameters, Excel rejected each definition outright. `[0]!` is the internal token for 'a name in this workbook' and is not something you can type back in. The exporter now maps them to `[Name]` and to a bare reference. Measured in Excel: **nil of 5 accepted before, 5 of 5 after**, and swapping the published definitions into the workbook in place of the shipped ones leaves all 17,003 numeric cells identical.
- **`nabla.f.SumDepreciateλ` shipped a later revision than its own published source**, inherited from the earlier workbook: the installed function carries a blank help row and a different, behaviour-identical test for its omitted argument. The source is brought up to the version that ships.

### Added

- `tools/verify_sources.py` compares every function in `src/` against the defined name that ships, and now runs in CI. It maps the 4 conventions that separate the stored form from the typed form rather than ignoring them: the `_xlfn.`/`_xlpm.`/`_xlws.` markers, `_xlop.Name` against `[Name]`, `[0]!Name` against a bare reference, and `SINGLE(x)` against `@x`. Mapping the parameter marker rather than stripping it is the point: stripping is what hid the defect above. Run against the previous release it reports all 6 divergences.

## 2026-08-18, TOC filter

- **The table of contents opened filtered.** The earlier workbook saved it with the Type slicer restricted to `Worksheet`, so 16 of the 66 entries, every one describing a table, were hidden on open with nothing to indicate they existed. The filter criteria and the row visibility stored alongside them also disagreed, because the row retyped from Worksheet to Function in the first round kept its old visibility. Both are cleared: the workbook now opens showing all 66 entries with every slicer button selected.
- The slicer itself was exercised in Excel and was never at fault. Each of its 3 buttons filters exclusively and correctly (1 Function, 16 Table, 49 Worksheet) and clearing restores all 66. The `<autoFilter>` element is retained, since the slicer binds to it; it simply carries no criteria now.

## 2026-08-18, later

### Run in Excel for the first time

Every prior release was reasoned about statically. Opening `nabla.xlsx` in Excel 365 and executing the functions found 4 defects that no amount of file inspection would have caught. The workbook itself recalculated cleanly: 1,129 formulas, no error cells.

- `DiminishingValueλ` returned `#NUM!` for an effective life of 2 years or less. Capping the rate at 100% drives `(1-Rate)` to zero, and Excel evaluates `0^0` as `#NUM!` rather than 1. Two years is an ordinary ATO effective life, so the function was unusable for a common case.
- `DiminishingValueλ` and `PrimeCostλ` silently under-depreciated any fractional effective life. `SEQUENCE` and `EXPAND` truncate a length of 6⅔ to 6 periods, and the residual write-off tested for the final period by comparing against the life rather than the period count, so it never fired. A 1,000 asset over 6⅔ years wrote off 882.34 and 899.96 respectively instead of 1,000, with no error shown. ATO effective lives are routinely fractional.
- `FinancialYearλ` gave the wrong answer for a range of dates, which is its headline use. `AND` is an aggregate: it collapsed the whole column to a single true or false, so every date inherited the first one's financial year. Labelling a column spanning 30 June produced one financial year for all of it.
- The published module source in `src/` had drifted from the compiled function. `FinancialYearλ` shipped one definition inside the workbook and a different, older one in `src/nabla.d.txt`. Anyone importing the source got a function that behaved differently from the one being documented.

### Fixes

- `DiminishingValueλ` guards the first period against `0^0`, derives its period count with `ROUNDUP` so a part year gets its own period, and writes the residual off against that count. Schedules now sum to cost for every life tested from one to 40 years, whole or fractional.
- `PrimeCostλ` derives its period count the same way and puts the part-year remainder in the final period.
- `FinancialYearλ` multiplies instead of using `AND`, so each date is evaluated on its own.
- `GSTAddλ` and `GSTExtractλ` return blank for a blank amount, so a part-filled column no longer fills with zeros.
- The compiled name and the readable module source are now generated from one expression per function, and `src/` and `functions.csv` are exported from the built workbook. They regenerate byte-identical to the previous hand-written files apart from the fixes above, so the drift was confined to `FinancialYearλ`.
- Restored the missing help-column delimiter in `RollingMinλ`, an earlier defect that collapsed its signature row.

### Added

- `tools/excel_selftest.ps1`: opens the workbook in Excel, forces a full rebuild, fails on any error cell, and runs 138 assertions covering all 16 effective lives, the GST and financial-year edge cases, and the demonstration worksheet. Every one of the four defects above fails this test on the previous build.
- The **Australian tax** worksheet now shows the totals written off by both depreciation methods, which is the property a bad effective life breaks, and labels its dates with a single spilled call so the array path is demonstrated rather than sidestepped by 4 separate scalar calls.

## 2026-08-18

### Verification round
- Added an **Australian tax** worksheet demonstrating all 5 Australian functions, with a table-of-contents entry and its own tab colour. They previously had no on-sheet presence at all.
- `DiminishingValueλ` now caps its rate at 100% (a life under 2 years previously wrote off more than cost) and writes the undeducted residual off in the final period, so a schedule sums to cost. The documented example changes to 400.00, 240.00, 144.00, 86.40, 129.60.
- `GSTAddλ` and `GSTExtractλ` no longer treat a blank Rate cell as nil GST; a blank now falls back to the 10% default.
- `FinancialYearλ` returns blank rather than FY1900 for empty cells, uses array-safe coercion, and handles a January financial-year start correctly.
- The `SEE ALSO` lines existed only in the compiled names, so an Excel Labs save would have silently deleted them. They are now in the module sources too.
- Fixed worked examples the 2-year date shift had invalidated: `CountDOWλ` stated 2 where it now returns 3, and `PeriodLabelλ` stated 2023 results against a 2025 input.
- Fixed frozen sample data that produced uninformative demonstrations: the `Periodsλ` yearly row spanned one day short of a year and returned 0, and the onboarding dates were spaced 30 days apart against a 12-year timeline so every customer landed in the first period.
- Replaced the 13 volatile `RANDARRAY` grids that the first performance pass missed, so no formula in the workbook is volatile except the sheet-name titles.
- Corrected earlier help defects: 2 missing column delimiters that collapsed a help row, and the misspelt `Liabilites` parameter.
- The GST helpers are listed under their own AUSTRALIAN TAX heading in the module index rather than inside the depreciation suite.
- Only the cover opens selected, and the table-of-contents columns were widened for the longer `nabla.*` names.

First nabla release, rebuilt from Ryan Duguid's earlier workbook of 6 July 2024.

### Renaming
- Renamed every function namespace, worksheet, AFE module and help reference from the earlier namespaces to the `nabla.*` scheme.
- Removed branded cover art, the cover video thumbnails and their YouTube link, Dropbox model links, and the source add-in credit line. A maths-citation video link in an IntOnIntλ source comment is retained as third-party credit.
- Help links to the earlier gists and site replaced with this repository's URL and relabelled 'Repository'; revision histories and creator metadata preserved.
- Workbook metadata retitled `nabla`.

### Australian English and conventions
- Spelling swept to Australian English in prose, help text and function names (`Amortiseλ`, `LabelAmortiseλ`, `SumAmortiseλ`, `AmortiseλDV`, amortisation terminology).
- Date number formats flipped to day-first (`d/m/yyyy`, `dd/mm/yyyy`, `dd/mm/yyyy h:mm`).
- Help examples and sample text dates rewritten day-first.
- Sample data Americanisms ported: currency label to AUD, `Apt.`/`Apartment` to `Unit`, `Wal*Art` to `Wool*Art`, household budget items to Pay/Home insurance/Strata levies/Petrol.
- Removed the foreign depreciation regime the earlier library carried: its function, method code, dispatch branch inside `Depreciateλ` and the special-case life, salvage and disposal handling that went with it, plus the foreign tax authority reference on the Data Validation sheet and the foreign accounting-standard paragraph on the `Depreciateλ` worksheet. The library is now Australian-only.
- Added 5 Australian functions, each with inline help, an AFE source module and a Name Manager description: `nabla.f.DiminishingValueλ` (ATO 200% diminishing value), `nabla.f.PrimeCostλ` (ATO prime cost), `nabla.f.GSTAddλ`, `nabla.f.GSTExtractλ` and `nabla.d.FinancialYearλ`.
- `Depreciateλ` method codes are now `SLN`, `SYD`, `DB`, `DDB`, `VDB`, `DV` and `PC`; the Data Validation sheet and the `DepreciateλDV` diagnostic list the same set.
- Worksheets print on A4.

### Dates
- Function version stamps set to 18 August 2026 (110 version lines across help blocks and About tables, plus the AFE modules).
- All sample and demonstration dates shifted forward 2 years, calendar-aware: text dates, ISO dates, every date-formatted serial cell (inputs, table data and cached outputs) and serial array constants; 29 February clamps to 28 February when the target year is not a leap year. Demo tables (rentals, loans, items) and their timeline anchors moved together, so every worked example stays internally consistent after recalculation.
- `fullCalcOnLoad` enabled so cached demo outputs refresh on first open.

### Fixes
- Defined `nabla.e.Aboutλ`; the earlier workbook called an about function on its own worksheet without defining it.
- Replaced the undefined `Sheetλ` title formula on 46 worksheets with a self-contained `TEXTAFTER(CELL("filename",A1),"]")` title; the earlier file cached `#NAME?` in every one.
- Replaced locale-fragile text-date arguments in `RANDBETWEEN` with `DATE()` calls.
- Removed a dead table-of-contents hyperlink to a worksheet that never existed, an empty Power Query mashup, orphaned rich-value image residue, the regenerable `calcChain` cache, and a merged cell left behind by the removed cover section. The table-of-contents row for that worksheet now correctly reads Function rather than Worksheet.
- Fixed typos: `Amoritization`, `Occurence`, `preceeding`, `dynamice`, 'click and worksheet name', and a misspelling of the author's name.
- Repaired an inherited `#REF!` argument in the TimelinePositionλ demo timeline and the `nabla.u.Aboutλ` text that suggested the wrong module name.
- Moved the first loan on the `Amortiseλ` worksheets to 1 March 2026. The earlier workbook started it a year before the model timeline with a 10-month term, so it was fully repaid before the first period and its 6 rows rendered as zeros; it now shows a partial schedule. The worksheet caption is restated to match.
- Ported the remaining foreign sample data: household budget items became Australian equivalents (Pay, Home insurance, Strata levies, Petrol), and the depreciation note on the `Depreciateλ` worksheet was rewritten without its foreign accounting-standard framing.
- Added Name Manager descriptions to every new defined name.
- Defined `nabla.d.Aboutλ`, which the earlier workbook shipped as source but never installed, so it returned #NAME?.
- Extended `tblMethods` to cover the added prime cost row, and fixed the table's own copy of the sample-date formula, which still held the pre-conversion text dates.
- Carried the 2-year date shift into help examples written with 2-digit years and into cached values beyond 2064, which an earlier bound had skipped.
- Fixed prose that the date shift had left stale ('that loan starts in 2020'), a doubled word introduced by the rename, and a US working-week aside in the occurrence-date help.
- Fixed further earlier typos: 'equally equally', 'specifice text', 'Some of Years'.

### Currency with Excel 365
- Six helpers whose job Excel 365 has since taken over natively (the 3 `RangeToDAλ` copies, `FilterContainsλ`, `SumPeriodsλ` and `SumContainsλ`) now carry a `SEE ALSO` line in their inline help pointing at `TRIMRANGE`, the `REGEX` functions and `GROUPBY`/`PIVOTBY`. Checked against Microsoft's documentation in August 2026.
- The cover sheet states the Excel requirement: Microsoft 365, or Excel 2024 and later.
- Replaced the earlier `Coming soon` webpage placeholders in 74 help blocks with the repository URL, and removed the duplicate `Website` line that repeated the `Repository` line in every About table.
- Drawing text is tagged `en-AU` so Excel stops spell-checking Australian prose against a US dictionary, and the Advanced Formula Environment project store now declares the `en-au` locale with day-first date order.

### Performance
- Replaced the 38 `RANDBETWEEN` formulas that generated the sample data with fixed values. They made 4,349 of 4,627 formula cells volatile, so every edit recalculated 93% of the workbook; one of them on the `TimelineOffsetλ` sheet alone drove 2,583 cells. Nothing but the sheet-name titles is volatile now.
- Cleared 4,243 stale always-calculate flags left on cells that no longer depend on anything volatile, and removed the table column formulas that would have re-injected the random data.
- The verification script now fails the build if a volatile function or an unjustified always-calculate flag reappears.
- Fixed sample data also makes every worked example reproducible, so the numbers match the captions on each open.

### Presentation
- Tab colours by module: dates navy, array essentials blue, financial teal, ratios green, and the cover, contents and reference sheets grey.
- Gridlines hidden on all 49 sheets.
- Every sheet opens at the top left, and the workbook opens on the cover rather than on whichever tab was last active.

### Packaging
- Removed the embedded printer configuration, which carried a printer name and a foreign default paper size.
- Repacked at maximum deflate; the workbook is smaller than the earlier file despite the added functions.
- Added `functions.csv`, a generated index of all 130 functions, and a GitHub Actions check that rebuilds the verification pass on every push.

### Typography
- Calibri and Calibri Light replaced with Aptos and Aptos Display across styles, theme and rich-text runs.

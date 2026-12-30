<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/banner-phone-light.svg">
    <source media="(max-width: 600px)" srcset=".github/assets/banner-phone.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/banner-light.svg">
    <img src=".github/assets/banner.svg" width="100%" alt="Ozzit. 202 native Excel LAMBDAs. No add-ins, no macros. Pixel art of a lambda in a circle beside the Ozzit wordmark in slab-serif block letters.">
  </picture>
</p>

<div align="center">

[![verify](https://github.com/ryanduguid/Ozzit/actions/workflows/verify.yml/badge.svg?branch=main)](https://github.com/ryanduguid/Ozzit/actions/workflows/verify.yml)
[![Codecov](https://codecov.io/gh/ryanduguid/Ozzit/graph/badge.svg)](https://codecov.io/gh/ryanduguid/Ozzit)
[![Mutation score (AFE decoding)](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fryanduguid%2FOzzit%2Fmain%2F.github%2Fmutation-score%2Fbadge.json)](.github/mutation-score/report.md)<br>
[![SonarCloud](https://sonarcloud.io/api/project_badges/measure?project=ryanduguid_Ozzit&metric=alert_status)](https://sonarcloud.io/summary/new_code?id=ryanduguid_Ozzit)
[![Codacy code quality](https://app.codacy.com/project/badge/Grade/ffd3c7d7645541179caea8a353bd3f86)](https://app.codacy.com/gh/ryanduguid/Ozzit/dashboard)
[![CodeQL](https://github.com/ryanduguid/Ozzit/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/ryanduguid/Ozzit/actions/workflows/codeql.yml)
[![dependency status](https://deps.rs/repo/github/ryanduguid/Ozzit/status.svg?path=tools/ozzit)](https://deps.rs/repo/github/ryanduguid/Ozzit?path=tools/ozzit)<br>
[![SLSA build provenance](.github/assets/badges/slsa.svg)](https://github.com/ryanduguid/Ozzit/attestations)
[![OpenSSF Scorecard](https://raw.githubusercontent.com/ryanduguid/.github/badges/ryanduguid/Ozzit.svg)](https://scorecard.dev/viewer/?uri=github.com/ryanduguid/Ozzit)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/15420/badge)](https://www.bestpractices.dev/projects/15420)
[![VirusTotal](.github/assets/badges/virustotal.svg)](https://github.com/ryanduguid/Ozzit/releases/latest)<br>
[![release](https://badgen.net/github/release/ryanduguid/Ozzit/stable?label=release&color=66023C&labelColor=000000)](https://github.com/ryanduguid/Ozzit/releases/latest)
![Excel: 365 or 2024+](.github/assets/badges/excel.svg)
[![licence: Apache-2.0](.github/assets/badges/licence.svg)](LICENSE)

[Start with a task](#start-with-a-task) · [FAQ](#faq) · [Use the workbook](docs/workbook-use.md) · [Function guide](docs/function-guide.md) · [Function index](functions.csv) · [Changes](CHANGELOG.md) · [Licence](LICENSE)

</div>

Ozzit is one Excel workbook of native LAMBDA functions under the `oz.` prefix, for
accountants and analysts modelling in Excel, with Australian GST and financial-year
helpers: 202 functions and 7 named help tables in release v3.17.0.

- **What it covers:** amortisation, depreciation, ratios including the ATO's small business
  benchmarks, a checked dated rate lookup and AASB 16 lessee schedules.
- **Nothing to install in Excel:** the functions need no add-in, macro, VBA or external
  dependency, so a copied function travels inside your own file.
- **Open to review:** each function is a native Excel `LAMBDA`, so a reviewer can read the
  arithmetic.

Ozzit is not a bookkeeping tool and never touches a ledger. The file carries a hidden
reference to the Advanced Formula Environment task pane used to author the functions; the
functions do not depend on it.

**Needs Microsoft 365 or Excel 2024 or later**, which support `LAMBDA` and dynamic
arrays. LibreOffice, Google Sheets and earlier Excel versions cannot evaluate the
functions. The [Apache License, Version 2.0](LICENSE) covers Ryan Duguid's
original work on `main`. See [NOTICE](NOTICE) for retained third-party terms.
Each earlier release keeps its own licence.

| Excel | Tested |
| --- | --- |
| Windows desktop | Yes: the native gates on the tracked workbook (Excel 16.0 build 20729, 30 December 2026) and a copy-cell install check on v3.4.2 (build 20430, 25 September 2026) |
| Mac | Not tested |
| Web | Not tested |
| Advanced Formula Environment import of `oz.txt` | Not tested |

The [cross-platform recalculation check](docs/workbook-use.md#check-recalculation-on-windows-mac-or-the-web) has 4 cases with expected spill values. All 4 passed on Windows Excel build 20625 on 23 November 2026. The [workbook build instructions](docs/workbook-source.md) reproduce the tracked workbook from text and verify its SHA-256.

**[Latest release](https://github.com/ryanduguid/Ozzit/releases/latest)** on GitHub, or install via [Homebrew](https://github.com/ryanduguid/homebrew-tap) (`brew install ryanduguid/tap/ozzit`, which installs the `ozzit` CLI and places `ozzit.xlsx`, `oz.txt` and `functions.csv` under `$(brew --prefix)/share/ozzit`).

- **[v3.17.0](https://github.com/ryanduguid/Ozzit/releases/tag/v3.17.0)**, published
  30 December 2026 from the cut dated 20 December 2026, with 202 functions.
  [Download ozzit.xlsx](https://github.com/ryanduguid/Ozzit/releases/download/v3.17.0/ozzit.xlsx)
  (725,356 bytes, SHA-256 `53abceb93efc4c2f6c706396b52296356675aa91c88b80ee63c5b51f2a620ada`).

Earlier releases and their digests are on the [releases page](https://github.com/ryanduguid/Ozzit/releases).

If you still use v3.4.2, read [what v3.5.0 fixed](#if-you-still-use-v342) first.

The example below is synthetic, and the reviewer decides the GST treatment.

**Input:** $1,100, assumed wholly taxable and GST-inclusive at 10%.

```excel
=oz.GSTExtractλ(1100)
```

**Output:** the cell displays $100.00 GST under currency formatting, reproduced in
Excel 16.0 build 20430 against the exact v3.4.2 release on 25 September 2026.
[Inputs, raw results and unchanged workbook hash](docs/reference-examples-v3.4.2.json).
The function returns the unrounded binary-float result,
99.999999999999986, so a caller who needs cent-exact totals wraps it in
`ROUND(...,2)`. The hand calculation is $1,100 / 11.

**Human decision:** Does the evidence establish that the whole supply is taxable?

[Browse 10 worked formulas](https://duguid.com.au/tools/ozzit/#functions),
including arguments, expected results and limits for v3.6.0.

<details>
<summary>Historical v3.2.0 screenshot</summary>

![Synthetic GST example in Excel: $1,100 input and oz.GSTExtractλ(1100) returning $100.00](assets/ozzit-gst-extract-synthetic.png)
Captured in Microsoft 365 using Ozzit v3.2.0, Australian tax!A19:B19; the reviewer still decides whether the supply is taxable.

This earlier image is retained as historical evidence. The current numerical
check above used a different workbook file.

</details>

## When Ozzit fits

Ozzit fits when you build models in Excel and want formulas a reviewer can read, with
Australian tax, GST and lease functions beside the general finance ones. Choose something
else when:

- you use LibreOffice, Google Sheets or a version of Excel before 2024, which cannot
  evaluate the functions
- you rely on Excel for Mac or the web, where Ozzit has not been tested
- you need bookkeeping, lodgment or a tool that decides a tax treatment for you.

## Start with a task

An Ozzit user does not need all 202 functions. Start with the task you need to complete.
For an individual's tax, start with `oz.IndividualTaxTotalλ` (from v3.14.0). It returns
income tax at the general rates, the 2% Medicare levy, the Medicare levy surcharge and
any compulsory study and training loan repayment, each on its own row, then the total
before tax offsets.

The example below is synthetic, and the reviewer decides residency, cover and
whether a study loan applies.

**Input:** a resident with $90,000 taxable income for the 2026-27 income year
(`IncomeYear` is `2027`, the year the income year ends). The optional arguments
keep their defaults: resident, full-year hospital cover and no study and training loan.

```excel
=oz.IndividualTaxTotalλ(90000, 2027)
```

**Output:** a 2-column table, unrounded.

| Component | Amount |
| --- | --- |
| Income tax | 17520 |
| Medicare levy | 1800 |
| Medicare levy surcharge | 0 |
| Study and training loan | 0 |
| Total | 19320 |

The hand calculation uses the ATO's
[2026-27 resident rates](https://www.ato.gov.au/tax-rates-and-codes/tax-rates-australian-residents):
15% of the $26,800 between $18,200 and $45,000 is $4,020, and 30% of the $45,000
between $45,000 and $90,000 is $13,500, so income tax is $17,520. The Medicare levy is 2% of
$90,000, $1,800. Hospital cover means no surcharge, and there is no loan to repay.
The native self-test asserts this exact result ('2026-27 default flags on $90,000'
in `tools/excel_selftest.ps1`). Pass `FALSE` as `PrivateCover` to test the
surcharge, or `TRUE` as `HasHELP` for a loan repayment.

**Human decision:** Was the person a resident for the whole year, and did they hold
hospital cover for all of it?

The loan and depreciation guides show the spilled result for a synthetic input
you can check by hand; the lease guide explains the 4 lessee functions.

| Task | Formula | Guide |
| --- | --- | --- |
| Individual tax total (income tax and levy to 2027-28; surcharge and study loan to 2026-27), from v3.14.0 | `=oz.IndividualTaxTotalλ(TaxableIncome, IncomeYear, [Resident], [PrivateCover], [HasHELP], [SurchargeIncome], [MLSBase], [Family], [Dependants], [RepaymentIncome])` | [Levy, surcharge, loan and what is left out](docs/australian-modelling.md#individual-tax-total) |
| Loan schedule | `=oz.Amortiseλ(Principals, APRs, Terms, StartDates)` | [100,000 at 5% over 60 months](docs/function-guide.md#dynamic-array-formula-walkthrough) |
| Depreciation | `=oz.DiminishingValueλ(Cost, Life)` | [1,000 over 5 years](docs/function-guide.md#dynamic-array-formula-walkthrough) |
| AASB 16 lease | `=oz.LeaseScheduleλ(Payments, Rate, [InAdvance])` for the liability, `=oz.ROUScheduleλ(Cost, Periods)` for the right-of-use asset | [Lessee functions and rate conversion](docs/australian-modelling.md#aasb-16-leases) |
| Practice or business calculator | Open the [standalone companion](templates/practice-calculators.xlsx); select one of its 21 calculators | [Inputs, assumptions and limits](docs/practice-improvements.md#using-the-companion) |
| PAYG withholding, from v3.7.0 | `=oz.PAYGWithholdingλ(Earnings, Coefficients, [Period])` with the payee's coefficients from the ATO's Schedule 1 | [What it applies and leaves out](docs/australian-modelling.md#payg-withholding) |
| Lease journals, from v3.8.0 | `=oz.LeaseJournalλ(LeaseSchedule, ROUSchedule, [Accounts])` from the 2 lease schedules | [Entries and AASB 16 paragraphs](docs/australian-modelling.md#lease-journals) |
| Hire purchase or chattel mortgage, from v3.8.0 | `=oz.HPScheduleλ(Financed, AnnualRate, Periods, [PeriodsPerYear], [InAdvance], [Balloon])`, journalled by `=oz.HPJournalλ(HPSchedule, [Accounts])` | [Schedule, rounding and journal](docs/australian-modelling.md#hire-purchase-and-chattel-mortgages) |
| Lease, hire purchase, loan or cash, from v3.8.0 | `=oz.FinanceCompareλ(CashFlows, DiscountRate, [PeriodsPerYear], [Labels])` | [Pre-tax present values](docs/australian-modelling.md#comparing-a-lease-hire-purchase-loan-or-cash) |
| Capital gains on shares or units, from v3.8.0 | `=oz.CGTParcelsλ(Parcels, Sales)` first in, first out, then `=oz.NetCapitalGainλ(IncomeYear, Gains, [Discountable], [Losses], [PriorLosses], [Entity])` for 2025-26 or 2026-27 | [Parcels, the 12 months and the discount](docs/australian-modelling.md#capital-gains) |
| Income tax on taxable income, from v3.8.0 | `=oz.IncomeTaxλ(TaxableIncome, IncomeYear, [Resident])` at the general rates for 2024-25 to 2027-28 | [Rates and what is left out](docs/australian-modelling.md#income-tax) |
| Division 7A minimum yearly repayment, from v3.8.0 | `=oz.Div7AMinRepaymentλ(OpeningBalance, BenchmarkRate, RemainingTerm)` under ITAA 1936 s 109E(6) | [Formula, term and what is left out](docs/australian-modelling.md#division-7a-minimum-yearly-repayment) |
| GST under the margin scheme, from v3.8.0 | `=oz.MarginSchemeGSTλ(Consideration, MarginBase)` under GST Act s 75-10 | [Margin, base and what is left out](docs/australian-modelling.md#margin-scheme-gst) |
| FBT gross-up, from v3.8.0 | `=oz.FBTGrossUpλ(TaxableValues, Type)` under FBTAA s 5B at 47% | [Factors and what is left out](docs/australian-modelling.md#fbt-gross-up) |
| Balancing adjustment on a depreciating asset | `=oz.BalancingAdjustmentλ(TerminationValue, AdjustableValue, [SumOfReductions], [TotalDecline])` under ITAA 1997 s 40-285, less non-taxable use under s 40-290 | [Reduction and what is left out](docs/australian-modelling.md#balancing-adjustment) |
| Division 296 tax on superannuation earnings, 2026-27 | `=oz.Division296Taxλ(TotalSuperEarnings, TotalSuperBalance, IncomeYear)` at 15% above a $3 million balance and a further 10% above $10 million, ITAA 1997 Subdivision 296-B | [Thresholds and what is left out](docs/australian-modelling.md#division-296-tax) |
| Division 7A loan schedule | `=oz.Div7AScheduleλ(LoanAmount, LoanYear, Term, [Repayments], [LodgmentDay], [Rates])`: each income year's minimum yearly repayment, interest, principal, shortfall and closing balance under ITAA 1936 s 109E, with interest on the daily balance as the ATO's Division 7A calculator works it | [Basis of each figure and what is left out](docs/australian-modelling.md#division-7a-loan-schedule) |
| Professional firm profit allocation risk | `=oz.ProfitAllocationλ(Returned, Entitlement, TaxPaid, [Benchmark], [Remuneration])`: PCG 2021/4's risk assessment factor scores, aggregate and risk zone; the gateways stay the practitioner's | [Factors, zones and what is left out](docs/australian-modelling.md#professional-firm-profit-allocation) |
| Personal services income results test | `=oz.PSIResultsTestλ(Amounts, ProducesResult, SuppliesTools, LiableForDefects)`: ITAA 1997 s 87-18 75% results test by contract; keeps rows with blank or `'Unknown'` facts unknown rather than coercing them to `FALSE` | [Limbs, unknown facts and what is left out](docs/australian-modelling.md#personal-services-income-results-test) |
| Division 296 tax projected by income year | `=oz.Division296Projectionλ(TotalSuperEarnings, OpeningBalance, ClosingBalance, IncomeYear, [DecemberCPI], [BaseCPI])`: 2026-27's enacted thresholds, later years indexed from the CPI you give | [Indexation and exact rounding](docs/australian-modelling.md#division-296-projection) |
| Lump sum payment in arrears tax offset, 2012-13 to 2026-27 | `=oz.LumpSumArrearsOffsetλ(TaxableIncome, IncomeYear, AccrualYears, Arrears, AccrualIncomes)` under ITAA 1936 ss 159ZR to 159ZRD, at each year's resident rates | [Test, rates and what is left out](docs/australian-modelling.md#lump-sum-payment-in-arrears-tax-offset) |
| Income test measures, 2024-25 to 2026-27 | `=oz.IncomeTestλ(Measure, Components, IncomeYear)`: income for surcharge purposes, Division 293 income, rebate income, repayment income, adjusted taxable income, co-contribution total income or spouse income for the spouse contribution offset | [Definitions, components and sources](docs/australian-modelling.md#income-test-measures) |
| FBT car taxable value | `=oz.FBTCarStatutoryλ(BaseValue, DaysAvailable, FBTYear, [EmployeeContribution])` under FBTAA s 9 and `=oz.FBTCarCostλ(OperatingCost, BusinessUse, [EmployeeContribution])` under s 10 | [Methods and what is left out](docs/australian-modelling.md#fbt-car-taxable-value) |
| Termination pay | `=oz.RedundancyTaxFreeλ(Payment, YearsOfService, IncomeYear, [TaxFreeUsed])` for the tax-free part of a genuine redundancy payment under ITAA 1997 s 83-170, 2007-08 to 2026-27, and `=oz.ETPTaxλ(Taxable, IncomeYear, AtPreservationAge, OtherTaxableIncome, [Excluded], [CapUsed])` for the ETP cap and whole-of-income cap split under s 82-10, 2024-25 to 2026-27 | [Caps, limits and what is left out](docs/australian-modelling.md#termination-pay) |
| Low-value and small business pools, from v3.8.0 | `=oz.LowValuePoolλ(OpeningBalance, LowCostAssets)` and `=oz.SmallBusinessPoolλ(OpeningBalance, Additions)`, a year in each column | [Rates, thresholds and what is left out](docs/australian-modelling.md#depreciation-pools) |

`oz.PAYGWithholdingλ` arrived in v3.7.0. It works out the amount before tax
offsets and the Medicare levy adjustment and does not apply either, or the extra
withholding for 53 or 27 pays. It does not choose the scale and does not do scale 4,
for a payee who has not given a TFN.

`oz.LeaseJournalλ`, `oz.HPScheduleλ`, `oz.HPJournalλ` and `oz.FinanceCompareλ` arrived
in v3.8.0. They are bookkeeping arithmetic: the comparison is before tax, and none
works out Division 240 of the Income Tax Assessment Act 1997 or GST input tax credits.

`oz.CGTParcelsλ` and `oz.NetCapitalGainλ` arrived in v3.8.0. They are arithmetic for
the 2025-26 and 2026-27 income years: they do not decide who can use the CGT discount,
apportion it for foreign or temporary residents, or apply the small business concessions.
`oz.IncomeTaxλ` applies the general rates only: no Medicare levy, tax
offsets or part-year tax-free threshold. `oz.Div7AMinRepaymentλ` is the
s 109E(6) arithmetic only: it does not decide whether a loan complies or a shortfall is a
dividend; nor does `oz.Div7AScheduleλ`, which works the yearly arithmetic of a
complying loan. `oz.ProfitAllocationλ` scores PCG 2021/4's risk assessment factors only:
it does not assess the gateways or decide whether the Guideline applies. `oz.MarginSchemeGSTλ` does not decide whether the margin scheme
applies or which base is right. `oz.FBTGrossUpλ` grosses up taxable values
only: it does not value a benefit or decide its type. `oz.LowValuePoolλ` and
`oz.SmallBusinessPoolλ` roll a pool forward; they do not decide which assets
belong in it.

[Open, copy functions and use modern Excel](docs/workbook-use.md) shows how to
copy a function into your own workbook.

To bring in every function at once, the Advanced Formula Environment in the Excel
Labs add-in imports a module from a GitHub gist. Microsoft's
[module import page](https://github.com/microsoft/Excel-Labs/blob/main/advanced-formula-environment/documentation/module-import.md),
last changed 9 February 2023 and read on 27 November 2026, says the add-in imports
only from a gist URL, reads the gist's single file, and does not allow tab or
carriage return characters in a module; `oz.txt` has neither, and the module tests
refuse either.

1. Download `https://raw.githubusercontent.com/ryanduguid/Ozzit/v3.17.0/oz.txt`;
   that file is that release's library as one module, and its 209 names match that
   release's workbook.
2. Signed in to GitHub, create a gist at <https://gist.github.com/> holding that
   file alone, unchanged. A secret gist works too, and anyone with its URL can read it.
3. In Excel, open the Advanced Formula Environment's Names tab, choose import, give
   the gist's URL and the module name `oz`.

Then type `=oz.` in a cell and pick a function from autocomplete. This route has
not been tested in Excel.

For an AI assistant, [the Ozzit skill](skills/ozzit/SKILL.md) routes function
selection and composition through the existing catalogue and approved workbook.
Copy `skills/ozzit` into the host's skill directory and supply the approved bundle
location and revision. Installing the skill does not install the Excel names.

Copilot in Excel's skill builder turns 'your preferred workflow, instructions,
previous prompts, or examples of completed work' into a reusable skill. Give it
the text of `skills/ozzit/SKILL.md` as the instructions, and supply `functions.csv`
and `oz.txt` from the approved bundle revision. Microsoft's
[What's New in Excel (October 2026)](https://techcommunity.microsoft.com/t5/excel-blog/what-s-new-in-excel-october-2026/ba-p/4549758)
post of 29 October 2026 says skill builder is rolling out on Windows, Mac and the
web; this route has not been tested.

In Claude Code the repository is also a plugin marketplace that installs the skill:

```text
claude plugin marketplace add ryanduguid/Ozzit
claude plugin install ozzit@ozzit
```

The marketplace follows `main`, which can be ahead of the latest release, so still supply the
approved bundle revision. Its manifests pass `claude plugin validate`; installing
it from GitHub has not been tested.

Claude for Excel (Pro, Max, Team and Enterprise) applies the Skills enabled in
your Claude settings. To add this one, zip the `skills/ozzit` folder, then in
Claude choose Customize, Skills, +, Create skill, Upload a skill, and turn it on;
code execution must be enabled. On Team and Enterprise an owner can provision it
for everyone instead. The zip holds only `SKILL.md`, so attach `functions.csv`
and `oz.txt` from the same release tag, or open its `ozzit.xlsx`, for the skill to
read. Steps as Anthropic's [Claude for Excel](https://claude.com/docs/office-agents/excel)
and [Skills](https://support.claude.com/en/articles/12512180-use-skills-in-claude)
pages gave them on 12 November 2026; this route has not been tested end to end.

## If you still use v3.4.2

**Fixed in v3.5.0, still present in v3.4.2.** One blank cell in a column of GST rates gives every row
10%, zero-rated rows included; one blank opening in `oz.Movementλ` sets every row's
opening to 0; and negative CFADS raises the balance in `oz.DebtSculptFixedλ` and
`oz.DebtSculptVariableλ`. One blank cell likewise gives every row the default in a
column of PeriodsPerYear for `oz.PeriodRateλ` and `oz.AnnualRateλ`, of Unit for
`oz.DateDifλ` and of Repeats for `oz.IsOccurrenceDateλ`, whose LastOccurrence column
reads no text date once another row holds a date or a blank. In v3.4.2, fill every such
cell and enter last occurrences as dates, or move to v3.5.0. Further changes and the DB/DDB compatibility limitations are recorded
under [v3.5.0 in the changelog](CHANGELOG.md).

## FAQ

**How do I get the functions into my workbook?**
Download `ozzit.xlsx` from the [latest release](https://github.com/ryanduguid/Ozzit/releases/latest),
check it against the release's `SHA256SUMS` and open it. To use a function in your
own workbook, copy one of its pale purple shaded cells across and Excel brings the
named LAMBDA with it, or import `oz.txt` as described above. Then type
`=oz.IndividualTaxTotalλ()` in an empty cell: it spills its own help.
[Open, copy functions and use modern Excel](docs/workbook-use.md) has the detail.

**Does it need macros, VBA or an add-in?**
No. `ozzit.xlsx` is an ordinary `.xlsx` with no add-in, macro, VBA or external
dependency, and `oz.IndividualTaxTotalλ` is a native Excel LAMBDA like every other
function. It needs Microsoft 365 or Excel 2024 or later; Excel for Mac and the web
have not been tested.

**Which income years does it cover?**
It depends on the function. `oz.IncomeTaxλ` and `oz.IndividualTaxTotalλ` cover
2024-25 to 2027-28 (`IncomeYear` 2025 to 2028) and refuse 2028-29 and later; for
2027-28, `oz.IndividualTaxTotalλ` refuses the Medicare levy surcharge test and study
and training loan repayments, whose thresholds the ATO has not published;
`oz.NetCapitalGainλ` takes only 2025-26 and 2026-27. The task table above gives the
years for each function that has them.

**Where do the rates come from, and how are they checked?**
From the legislation or ATO page each function's guide cites, with the date it was
read. [The individual tax total guide](docs/australian-modelling.md#individual-tax-total)
cites the *Medicare Levy Act 1986* s 6 and the ATO's surcharge and study loan
repayment pages, and `oz.IncomeTaxλ` follows Schedule 7 of the *Income Tax Rates Act 1986*.
The native self-test checks `oz.IndividualTaxTotalλ` against ATO worked examples,
including 3 of its 2026-27 study loan repayment examples; the latest run is recorded
under 'Verification and attribution' below.

**Does the total include tax offsets?**
No. `oz.IndividualTaxTotalλ` leaves out tax offsets, Medicare levy low-income
reductions and exemptions, part-year residency or hospital cover and study loan
balance caps, so work those out separately. Each component is its own row, so you
can rework any of them by hand as in the example above. `oz.IncomeTestλ` builds the
surcharge and repayment income it can take; the reviewer decides which amounts belong.

## Alternatives

Ozzit is a finance-focused LAMBDA library with Australian helpers. As read on 5 November 2026,
general-purpose libraries cover nearby ground: a documented library of more than 50 functions
importable from a gist, a 97-function dynamic-array library in 10 categories and a general
MIT-licensed library.

As read on 13 November 2026, AI assistants built into or added to Excel, including the 2 hosts
above, work on your workbook on request rather than supplying a fixed function library.

[Similar tools and improvement decisions](docs/practice-improvements.md) compares the companion
calculators with similar calculators.

<details>
<summary>Capture evidence, guides, verification and licence</summary>

The workbook also holds inline help and editable demonstration worksheets.

## Capture evidence

The 6 September 2026 capture used Excel 16.0 build 20326. The released workbook opened without a repair prompt and a full calculation rebuild returned numeric 100 for the displayed formula.

v3.2.0 release asset SHA-256: `13df5eb0e2e7a3d1b17a743a990c30adfd187d409be133996ec154543e78ff28`.

The [capture record and PowerShell reproduction](docs/native-gst-capture.md) preserve the Excel command, returned value, crop and image fingerprint.

The screenshot uses a disposable copy with a synthetic label, an explicit argument in B19 and currency formatting. It certifies this example in v3.2.0. The v3.4.2 workbook is a different file; its full native gate results are recorded in its release notes and in [CHANGELOG.md](CHANGELOG.md). The shipped workbook was not edited.

## Guides

The Ozzit guides are grouped as how-to, reference and background pages.

How-to:

- [Open, copy functions and use modern Excel](docs/workbook-use.md)
- [Separate 13-week cash-flow template](docs/cash-flow-template.md)

Reference:

- [Modules, worksheets and formula walkthroughs](docs/function-guide.md)
- [Australian conventions and lease modelling](docs/australian-modelling.md)
- [Ratio definitions: the arithmetic, periods and balances each ratio expects](docs/ratio-definitions.md)
- [Function index](functions.csv), [source views](src/) and the whole library as one Advanced Formula Environment module, [oz.txt](oz.txt)

Background:

- [Comparing a modelling schedule with an accounting carrying amount](docs/depreciation-comparison.md)
- [Similar tools, improvement decisions and Mermaid colours](docs/practice-improvements.md)
- [Modelling conventions: where Ozzit follows or departs from the FAST Standard and the ICAEW Financial Modelling Code](docs/modelling-conventions.md)

## Verification and attribution

v3.5.0, dated 19 October 2026, is under Apache-2.0. It was published on 19 October 2026 from the signed tag `v3.5.0` on commit `40b0408c3f1bd9a9cea7cf1580bd039bcba03fde`, after the native gates [RELEASING.md](RELEASING.md) requires ran on the exact file it ships. The [release page](https://github.com/ryanduguid/Ozzit/releases/tag/v3.5.0) carries `ozzit.xlsx`, `provenance.json` and `SHA256SUMS`, and GitHub reports the release immutable. [The v3.5.0 changes](CHANGELOG.md) describe what it adds. v3.4.2 (dated 16 September 2026, published 20 September 2026 from commit `621af0e265306f00a83e17c4d27dca09031c5ccd`) and earlier releases remain under MIT.

**v3.6.0**, cut dated 14 November 2026, is under the Ryan Duguid Public Attribution Licence 1.0.
Its [citation metadata](CITATION.cff) names the cut. Cite the signed tag `v3.6.0` on commit
`50eeb90aaed628e73b54cdac74d28eddc44643bb`; GitHub reports its
[release page](https://github.com/ryanduguid/Ozzit/releases/tag/v3.6.0) immutable. [The v3.6.0 changes](CHANGELOG.md) describe the workbook and
source views included in this cut, and its known issues. [RELEASING.md](RELEASING.md)
requires the 18 gates and exact-candidate approval before a release is published.

**v3.7.0**, cut dated 18 November 2026, is under the Ryan Duguid Public Attribution Licence 1.0.
Its [citation metadata](CITATION.cff) names the cut. Cite the signed tag `v3.7.0` on commit
`44257fc252afc67e87c3788776d10f67663a3136`; GitHub reports its
[release page](https://github.com/ryanduguid/Ozzit/releases/tag/v3.7.0) immutable. [The v3.7.0 changes](CHANGELOG.md) describe what it adds and fixes.

**v3.8.0**, cut dated 24 November 2026, is under the Apache License, Version 2.0.
Its [citation metadata](CITATION.cff) names the cut. Cite the signed tag `v3.8.0` on commit
`4c9daa4b5018653c22412da18cb310850ad30c7b`; GitHub reports its
[release page](https://github.com/ryanduguid/Ozzit/releases/tag/v3.8.0) immutable. [The v3.8.0 changes](CHANGELOG.md) describe what it adds, fixes and changes.

**v3.9.0**, cut dated 1 December 2026, is under the Apache License, Version 2.0.
Its [citation metadata](CITATION.cff) names the cut. Cite the signed tag `v3.9.0` on commit
`350e12f83d92cc09183bc0bd8658b77ec2947d02`; GitHub reports its
[release page](https://github.com/ryanduguid/Ozzit/releases/tag/v3.9.0) immutable. [The v3.9.0 changes](CHANGELOG.md) describe what it adds, fixes and changes.

**v3.10.0**, cut dated 4 December 2026, is under the Apache License, Version 2.0.
Its [citation metadata](CITATION.cff) names the cut. Cite the signed tag `v3.10.0` on commit
`6193bea0659dab945c8cff2a3a0e9d27f7c514b2`; GitHub reports its
[release page](https://github.com/ryanduguid/Ozzit/releases/tag/v3.10.0) immutable. [The v3.10.0 changes](CHANGELOG.md) describe what it adds and changes.

**v3.11.0**, cut dated 5 December 2026, is under the Apache License, Version 2.0.
Its [citation metadata](CITATION.cff) names the cut. Cite the signed tag `v3.11.0` on commit
`4aa9f6958c6007394c8f3d405677a6cb2e67ff33`; GitHub reports its
[release page](https://github.com/ryanduguid/Ozzit/releases/tag/v3.11.0) immutable. [The v3.11.0 changes](CHANGELOG.md) describe what it adds and changes.

**v3.12.0**, cut dated 5 December 2026, is under the Apache License, Version 2.0.
Its [citation metadata](CITATION.cff) names the cut. Cite the signed tag `v3.12.0` on commit
`04a6cf6da5b5860490bd7251449e9b4cc2f0a302`; GitHub reports its
[release page](https://github.com/ryanduguid/Ozzit/releases/tag/v3.12.0) immutable. [The v3.12.0 changes](CHANGELOG.md) describe what it adds, fixes and changes.

**v3.13.0**, cut dated 12 December 2026, is under the Apache License, Version 2.0.
Its [citation metadata](CITATION.cff) names the cut. Cite the signed tag `v3.13.0` on commit
`3f676f9a2fca1c408e16833478dc7d188ce4fbc9`; GitHub reports its
[release page](https://github.com/ryanduguid/Ozzit/releases/tag/v3.13.0) immutable. [The v3.13.0 changes](CHANGELOG.md) describe what it adds.

**v3.14.0**, cut dated 18 December 2026, is under the Apache License, Version 2.0.
Its [citation metadata](CITATION.cff) names the cut. Cite the signed tag `v3.14.0` on commit
`be8c8e3b5bc54c67e3ae3142ad3dc267f6edeca7`; GitHub reports its
[release page](https://github.com/ryanduguid/Ozzit/releases/tag/v3.14.0) immutable. [The v3.14.0 changes](CHANGELOG.md) describe what it adds and changes.

**v3.15.1**, cut dated 19 December 2026, is under the Apache License, Version 2.0.
Its [citation metadata](CITATION.cff) names the cut. Cite the signed tag `v3.15.1` on commit
`ef97a54c1f979568cf2be02d6c80577bba9d0f56`; GitHub reports its
[release page](https://github.com/ryanduguid/Ozzit/releases/tag/v3.15.1) immutable. It
supersedes the unpublished signed tag `v3.15.0`. [The v3.15.1 and v3.15.0 changes](CHANGELOG.md) describe what it adds and changes.

**v3.16.0**, cut dated 20 December 2026, is under the Apache License, Version 2.0.
Its [citation metadata](https://github.com/ryanduguid/Ozzit/blob/1a83532c0e171e28db87c2d6cb0a0f4378e5d017/CITATION.cff) names the cut.
Cite the signed tag `v3.16.0` on commit `5add0ca7e28515ef0dfb67a2711e24ce273baa49`.
GitHub reports the [release](https://github.com/ryanduguid/Ozzit/releases/tag/v3.16.0) as immutable.
See the [v3.16.0 changes](CHANGELOG.md).

**v3.17.0** is under the Apache License, Version 2.0. Its [citation metadata](CITATION.cff)
records publication on 30 December 2026. Cite the signed tag `v3.17.0` on commit
`865f563fc53325780e1db6bdd44739fb25aab217`. GitHub reports the
[release](https://github.com/ryanduguid/Ozzit/releases/tag/v3.17.0) as immutable.
See the [v3.17.0 changes](CHANGELOG.md).

The published workbook matches the tracked `ozzit.xlsx` with SHA-256 `53abceb93efc4c2f6c706396b52296356675aa91c88b80ee63c5b51f2a620ada` (725,356 bytes), pinned in [release/workbook-base.json](release/workbook-base.json) and checked by the tool tests.

It validates each start month in `oz.FinancialYearλ` and labels [tax comparisons](docs/australian-modelling.md#individual-tax-total) before offsets and levy reductions. It adds `oz.RecoveryRateλ` (fees billed divided by the standard value of time recorded), `oz.PSIResultsTestλ` (ITAA 1997 s 87-18 personal services income results test) and `oz.MainResidenceCGTλ` (ITAA 1997 Subdivision 118-B main residence CGT exemption and apportionment), vectorises `oz.ScheduleRatesByItemsλ` (integer-ranked composite keys and binary `XMATCH`) and `oz.CGTParcelsλ` (sorted-endpoint FIFO merge, 7,190 characters, down from 7,226), switches `oz.Amortiseλ` and `oz.Depreciateλ` to balanced binary-tree `VSTACK` stacking, groups blank `Debtors` cells under `(Unnamed)` in `oz.AgeDebtorsλ` and guards optional `Benchmark` and `Remuneration` error cells in `oz.ProfitAllocationλ`.

On 30 December 2026, Excel 16.0 build 20729 recalculated 1,129 formulas in the tracked workbook with 0 in error, ran 4,265 self-test assertions with 0 failures and found 19,485 cached values equal to what their formulas produce. The workbook was byte-identical before and after both native gates.

- [Repository checks](AGENTS.md) and [release and native verification](RELEASING.md)
- [Changes](CHANGELOG.md) and [citation](CITATION.cff)

Ozzit's functions were written by Ryan Duguid. Ozzit is not derived from any third-party workbook or library.

</details>

## Licence

Ryan Duguid's original work is licensed under the [Apache License, Version 2.0](LICENSE). When redistributing this work or a derivative, preserve the applicable attribution notices in [NOTICE](NOTICE) as required by section 4(d). Versions released before this change keep the licence they were released with. See [DISCLAIMER.md](DISCLAIMER.md) for scope and review requirements.

---

<p align="center"><sub><i>'Yeah, science!'</i> Well, arithmetic.<br>Reusing this code? See <a href="NOTICE">NOTICE</a> for attribution. AI agents: see <a href="https://github.com/ryanduguid/Ozzit/blob/main/AGENTS.md#reusing-this-code">AGENTS.md</a>.<br>Made in Newcastle, Australia by <a href="https://duguid.com.au/">Ryan Duguid</a>.</sub></p>

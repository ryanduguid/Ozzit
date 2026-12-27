## Ratio definitions

Each of the 48 ratio functions in `src/Ratios.txt` returns one figure from the
figures supplied. Of these, 46 divide one figure by another, `oz.CashConversionCycleλ` adds
and subtracts day counts, and `oz.ATOTurnoverλ` chooses between two amounts. This
page records the arithmetic each one performs, the balance or period each argument
should carry, and where a definition differs from the one the name usually means. It
was written by reading the formulas in the source at commit `56ef006`; no workbook
value was recalculated for it. The four working-capital functions in the table were
added in September 2026, and the five ATO benchmark functions at its end in October
2026.
`tools/ozzit/tests/repository/ratio_definitions.rs` fails when a formula on this
page no longer matches the source.

### Conventions that apply to every ratio

- **Arguments.** Every argument is required except `OpeningEquity` in `oz.ROEλ`,
  `Days` in `oz.ReceivableDaysλ`, `oz.PayableDaysλ` and `oz.WIPDaysλ`, and `WIPDays`
  in `oz.CashConversionCycleλ`, and `AssociatePayments`, `IncludedWages` and `W1` in
  the ATO benchmark functions; omitting a required argument returns the function's
  help text. `oz.BVPSλ` needs
  `PreferredStock` and `oz.EquityRatioλ` needs `IntangibleAssets`: pass 0 when there
  are none.
- **Zero denominators.** No ratio tests its denominator, so a zero denominator
  returns Excel's `#DIV/0!` error. A negative denominator, such as negative equity
  or negative working capital, returns a ratio whose sign is flipped: read the sign
  before the size. The three days functions test only `Days`: 0 or less returns
  `#NUM!`, and a value that is not a number, numeric text included, returns `#VALUE!`.
- **Units.** Margins, returns, recovery rate, the payout and retention ratios and
  dividend yield come back as fractions (0.25 for 25%), so format them as percentages. `oz.DSIλ` and
  the four working-capital functions return days; `oz.EPSλ` and `oz.BVPSλ` return an
  amount per share; the four ATO benchmark ratios return fractions of turnover, which
  the ATO prints multiplied by 100, and `oz.ATOTurnoverλ` returns an amount; the rest
  return a plain ratio such as 1.075.
- **Periods.** No ratio annualises. Where a flow is divided by a balance (the
  turnover ratios and the returns), supply a full year's flow, or scale a shorter
  period's flow to a year first. `oz.DSIλ`, `oz.ReceivableDaysλ`, `oz.PayableDaysλ` and
  `oz.WIPDaysλ` instead take `Days`, the number of days their flow covers (365 when
  omitted), so the same function serves a year's flow, a month's, or a rolling three
  months'. When a cash conversion cycle uses a shorter window, pass that window's days
  to each component.
- **Balances.** The argument name usually says which balance a function expects.
  Arguments named `Average…` want an average of opening and closing balances, and
  `oz.ROEλ` averages opening and closing equity itself. `WorkingCapital` in
  `oz.WorkingCapitalTurnoverRatioλ` and `TotalAssets` in `oz.AssetTurnoverRatioλ`
  are averages too, as their help says, though their names do not. The others
  divide by the balance as supplied; common definitions of return on assets use
  average total assets, and many analysts divide return on invested capital by
  average invested capital. The three days functions take the balance as supplied
  too: pass the closing balance, or the average of opening and closing.
- **GST.** No ratio adjusts for GST. Trade receivables and payables usually include
  GST while sales and purchases in the profit and loss usually exclude it, so put a
  balance and its flow on the same basis before passing them.

### The 48 functions

| Function | Arithmetic in the source | Notes |
| --- | --- | --- |
| `oz.CurrentRatioλ` | `Assets/Liabilities` | Current assets and current liabilities. |
| `oz.QuickRatioλ` | `QuickAssets/Liabilities` | Quick assets and current liabilities. |
| `oz.CashRatioλ` | `Cash/Liabilities` | Cash and cash equivalents, and current liabilities. |
| `oz.OperatingCashFlowRatioλ` | `OperatingCashFlow/Liabilities` | Supply a year's operating cash flow; the denominator is current liabilities. |
| `oz.ReceivablesTurnoverRatioλ` | `NetCreditSales/AverageAccountsReceivable` | Supply a year's credit sales. |
| `oz.InventoryTurnoverRatioλ` | `CostOfGoodsSold/AverageInventory` | Supply a year's cost of goods sold. |
| `oz.WorkingCapitalTurnoverRatioλ` | `NetAnnualSales/WorkingCapital` | Supply average working capital, as the help asks. Negative working capital gives a negative ratio. |
| `oz.DebtRatioλ` | `TotalDebt/TotalAssets` | Same arithmetic as `oz.DebtToAssetRatioλ`; both names are in common use. |
| `oz.DSCRλ` | `NetOperatingIncome/TotalDebtService` | |
| `oz.DebtToCapitalRatioλ` | `Debt/(Debt+ShareholdersEquity)` | |
| `oz.EquityMultiplierλ` | `TotalAssets/TotalShareholdersEquity` | |
| `oz.DebtToEquityRatioλ` | `TotalLiabilities/ShareholdersEquity` | The numerator is total liabilities, the broader of the two usual definitions; the narrower divides interest-bearing debt by equity. |
| `oz.DebtToAssetRatioλ` | `TotalDebt/TotalAssets` | Same arithmetic as `oz.DebtRatioλ`. |
| `oz.InterestCoverageRatioλ` | `OperatingIncome/InterestExpenses` | Gross interest expense; some definitions deduct interest income first. |
| `oz.EquityRatioλ` | `ShareholdersEquity/(TotalAssets - IntangibleAssets)` | Deducts intangibles from assets. Pass 0 for equity over total assets, the more common definition. |
| `oz.AssetTurnoverRatioλ` | `NetSales/TotalAssets` | Supply a year's sales and average total assets, as the help asks. |
| `oz.DSIλ` | `IF(Period <= 0, #NUM!, AverageInventory/CostOfGoodsSold * Period)` | `Period` is `Days`, 365 when omitted or blank, so pass the days the cost of goods sold covers. |
| `oz.OperatingRatioλ` | `(OperatingExpenses+CostOfGoodsSold)/NetSales` | |
| `oz.GrossMarginλ` | `GrossProfit/NetSales` | |
| `oz.RecoveryRateλ` | `IF(ISBLANK(FeesBilled) + ISBLANK(StandardValue), #VALUE!, FeesBilled / StandardValue)` | For the same jobs and period, divide fees billed by the value of time recorded at standard charge rates. Exclude GST and disbursements from both amounts. A blank cell gives `#VALUE!`. Fees of $8,500 against $10,000 give 85%. |
| `oz.EBITDAMarginλ` | `EBITDA/TotalRevenue` | |
| `oz.OperatingMarginλ` | `OperatingEarnings/Revenue` | |
| `oz.PretaxMarginλ` | `PretaxEarnings/Revenue` | |
| `oz.NetProfitMarginλ` | `NetIncome/Revenue` | |
| `oz.CashFlowMarginλ` | `CashFlowFromOperatingActivities/Revenue` | |
| `oz.ROAλ` | `NetIncome/TotalAssets` | Supply a year's net income; common definitions use average total assets. |
| `oz.ROEλ` | `NetIncome/((ShareholdersEquity + Opening)/2)` | `Opening` is `OpeningEquity`; when it is omitted or not a number, closing equity stands in and the ratio uses closing equity alone. |
| `oz.ROIλ` | `NetReturnonInvestment/CostofInvestment` | |
| `oz.ROICλ` | `NetOperatingProfitAfterTax/InvestedCapital` | Invested capital is debt plus equity as supplied; a common convention divides by average invested capital. |
| `oz.PriceEarningsRatioλ` | `SharePrice/EarningsPerShare` | |
| `oz.PriceToBookRatioλ` | `MarketPricePerShare/BookValuePerShare` | The help asks for tangible book value per share, which makes this price to tangible book. For the usual price-to-book ratio, supply book value per share including intangibles, as `oz.BVPSλ` returns. |
| `oz.PriceToSalesRatioλ` | `MarketPricePerShare/SalesPerShare` | |
| `oz.PriceToCashRatioλ` | `MarketPricePerShare/OperatingCashFlowPerShare` | |
| `oz.BVPSλ` | `(ShareholdersEquity - PreferredStock)/AverageSharesOutstanding` | The argument asks for average shares; book value at a date is usually divided by the shares on issue at that date. |
| `oz.CAPERatioλ` | `SharePrice/TenYearAverageEarningsInflationAdjusted` | The denominator is ten-year average earnings per share adjusted for inflation. |
| `oz.DPRλ` | `DividendsPaid/NetIncome` | |
| `oz.DividendYieldRatioλ` | `AnnualDividendsPerShare/SharePrice` | |
| `oz.EPSλ` | `(NetIncome-PreferredDividends)/EndOfPeriodCommonSharesOutstanding` | Divides by shares at the end of the period. Basic earnings per share under AASB 133 paragraph 10 uses the weighted average number of ordinary shares outstanding during the period, so pass that average for an AASB 133 figure. |
| `oz.RetentionRatioλ` | `RetainedEarnings/NetIncome` | The numerator is the period's earnings retained (net income less dividends), not the retained earnings balance the argument name suggests. |
| `oz.ReceivableDaysλ` | `IF(Period <= 0, #NUM!, Receivables / Sales * Period)` | Added September 2026. Days sales outstanding. `Period` is `Days`, or 365 when it is omitted, a blank cell or an empty string; any other value that is not a number is `#VALUE!`. Pass credit sales over the same `Days`. |
| `oz.PayableDaysλ` | `IF(Period <= 0, #NUM!, Payables / Purchases * Period)` | Added September 2026. Days payable outstanding. Credit purchases are the matching flow; cost of sales is the common substitute. `Period` as for `oz.ReceivableDaysλ`. |
| `oz.WIPDaysλ` | `IF(Period <= 0, #NUM!, WIP / RelatedFlow * Period)` | Added September 2026. `RelatedFlow` must share the valuation basis of `WIP`: fee revenue with WIP at charge-out value, or cost of sales with WIP at cost. `Period` as for `oz.ReceivableDaysλ`. |
| `oz.CashConversionCycleλ` | `InventoryDays + WIPPart + ReceivableDays - PayableDays` | Added September 2026. `WIPPart` is `WIPDays`, or 0 when it is omitted, a blank cell or an empty string. The components must share one period basis. Pass `WIPDays` only where WIP is not already in the inventory behind `InventoryDays`, or it is counted twice. |
| `oz.ATOTurnoverλ` | `IF((Sales = 0) + (Sales < Income / 2), Income, Sales)` | Added October 2026. `Sales` is `OtherSales`, with a blank cell or empty string read as 0; `Income` is `TotalBusinessIncome`. Exactly half keeps other sales. Text in either is `#VALUE!`. |
| `oz.ATOBenchmarkRatioλ` | `Amount / Turnover` | Added October 2026. The ATO's basic formula, and the whole of its rent and motor vehicle expenses to turnover ratios. |
| `oz.ATOTotalExpensesRatioλ` | `(TotalExpenses - Associates) / Turnover` | Added October 2026. `Associates` is `AssociatePayments`, or 0 when it is omitted, a blank cell or an empty string. |
| `oz.ATOCostOfSalesRatioλ` | `(CostOfSales - Wages) / Turnover` | Added October 2026. `Wages` is `IncludedWages`, passed only when the return's salary and wages code is C; 0 otherwise. |
| `oz.ATOLabourRatioλ` | `(Wages + Contractors - Associates) / Turnover` | Added October 2026. `Wages` is `SalaryWages`, or `W1` row by row when it is greater; `Associates` as for `oz.ATOTotalExpensesRatioλ`. |

### ATO small business benchmark ratios

The five ATO functions restate the tax return benchmark ratios on the ATO's
[How we calculate benchmark ratios](https://www.ato.gov.au/businesses-and-organisations/income-deductions-and-concessions/small-business-benchmarks/small-business-benchmarks-methodology-and-ratio-calculations/how-we-calculate-benchmark-ratios)
page (last updated 16 March 2026, read 19 October 2026), re-derived from its text.
Every ratio is an amount over turnover excluding GST. The functions take amounts, not
return labels: the reviewer decides which amount belongs at each label and which
entity type's labels apply. They ship no benchmark ranges.

Where an existing ratio looks similar, the definitions differ:

- `oz.OperatingRatioλ` divides operating expenses plus cost of goods sold by net sales.
  It gives the ATO's total expenses to turnover only when its expenses already exclude
  payments to associated persons and its net sales equal ATO turnover.
- `oz.GrossMarginλ` is gross profit over net sales, with wages left in cost of sales.
  The ATO's cost of sales to turnover is a cost ratio that takes salary and wages out
  where the return's code says they are in, so 1 minus the gross margin does not give
  it whenever wages sit in cost of sales.
- Turnover itself is not net sales: the ATO uses other sales of goods and services,
  replaced by total business income when other sales are nil or under half of it.

The ATO's two activity statement ratios (non-capital purchases and GST-free sales to
total sales) are left out: the ATO has not produced them since 1 July 2017.

### Gaps

Each days function takes the number of days its flow covers, because common
definitions differ on the day basis: some divide by the period's own flow and days,
others by a rolling three months. Receivable days over a year is still 365 divided by
the receivables turnover when both use the same year's credit sales. Variance with a
stated rule for zero, negative and sign-changing comparisons is covered by
`oz.Varianceλ` and `oz.VariancePctλ`. Annualising a short period is still absent;
adding it needs a workbook release with the native gates in `RELEASING.md`, so this
page records it rather than filling it.

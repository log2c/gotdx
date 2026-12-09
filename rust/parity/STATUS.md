# gotdx Rust Parity Status

- Module: `github.com/bensema/gotdx`
- Inventory Go version: `go1.27.0`
- Inventory git commit: `c01a48c3d3da60c1242b8a6ef86c72e018ac5483`
- Protocol fixtures: `16`

## Families

| Family | Status | Go symbols | Rust-matched | Coverage | Reason |
| --- | --- | ---: | ---: | ---: | --- |
| types | ported | 237 | 237 | 100.0% |  |
| proto-main | partial | 252 | 149 | 59.1% | M1 main-market codecs only; shared files also contain M2+ types (F10/blocks/files). |
| proto-deferred | deferred | 449 | 0 | 0.0% | Ex/MAC/F10/file/experimental protocols are scheduled for M2-M5. |
| client-m1 | partial | 149 | 62 | 41.6% | M1 pool/guard/execute + main-market low/high-level methods; remaining methods are M2-M5. |
| client-deferred | deferred | 358 | 1 | 0.3% | Ex/MAC/F10/file/subscriber/ICFQS/cache and experimental clients are scheduled for later milestones. |

## Deferred / missing symbols (first 80)


### proto-main

- `func:proto/get_company_info.go.NewGetCompanyCategory`
- `func:proto/get_company_info.go.NewGetCompanyContent`
- `func:proto/get_company_info.go.NewGetFinanceInfo`
- `func:proto/get_company_info.go.NewGetXDXRInfo`
- `method:proto/get_company_info.go.BuildRequest`
- `method:proto/get_company_info.go.ParseResponse`
- `method:proto/get_company_info.go.Response`
- `method:proto/get_company_info.go.BuildRequest`
- `method:proto/get_company_info.go.ParseResponse`
- `method:proto/get_company_info.go.Response`
- `method:proto/get_company_info.go.BuildRequest`
- `method:proto/get_company_info.go.ParseResponse`
- `method:proto/get_company_info.go.Response`
- `method:proto/get_company_info.go.BuildRequest`
- `method:proto/get_company_info.go.ParseResponse`
- `method:proto/get_company_info.go.Response`
- `type:proto/get_company_info.go.CompanyCategory`
- `type:proto/get_company_info.go.GetCompanyCategory`
- `type:proto/get_company_info.go.GetCompanyCategoryReply`
- `type:proto/get_company_info.go.GetCompanyCategoryRequest`
- `type:proto/get_company_info.go.GetCompanyContent`
- `type:proto/get_company_info.go.GetCompanyContentReply`
- `type:proto/get_company_info.go.GetCompanyContentRequest`
- `type:proto/get_company_info.go.GetXDXRInfo`
- `type:proto/get_company_info.go.GetXDXRInfoReply`
- `type:proto/get_company_info.go.GetXDXRInfoRequest`
- `type:proto/get_company_info.go.XDXRItem`
- `func:proto/get_history_minute_time_data.go.NewGetHistoryMinuteTimeData`
- `method:proto/get_history_minute_time_data.go.BuildRequest`
- `method:proto/get_history_minute_time_data.go.ParseResponse`
- `method:proto/get_history_minute_time_data.go.Response`
- `func:proto/get_history_transaction_data.go.NewGetHistoryTransactionData`
- `method:proto/get_history_transaction_data.go.BuildRequest`
- `method:proto/get_history_transaction_data.go.ParseResponse`
- `method:proto/get_history_transaction_data.go.Response`
- `func:proto/get_index_bars.go.FixKlineTimeIndexBar`
- `func:proto/get_index_bars.go.NewGetIndexBars`
- `method:proto/get_index_bars.go.BuildRequest`
- `method:proto/get_index_bars.go.ParseResponse`
- `method:proto/get_index_bars.go.Response`
- `method:proto/get_index_bars.go.GetRisePrice`
- `method:proto/get_index_bars.go.GetRiseRate`
- `func:proto/get_index_info.go.NewGetIndexInfo`
- `method:proto/get_index_info.go.BuildRequest`
- `method:proto/get_index_info.go.ParseResponse`
- `method:proto/get_index_info.go.Response`
- `func:proto/get_index_momentum.go.NewGetIndexMomentum`
- `method:proto/get_index_momentum.go.BuildRequest`
- `method:proto/get_index_momentum.go.ParseResponse`
- `method:proto/get_index_momentum.go.Response`
- `func:proto/get_minute_time_data.go.NewGetMinuteTimeData`
- `method:proto/get_minute_time_data.go.BuildRequest`
- `method:proto/get_minute_time_data.go.ParseResponse`
- `method:proto/get_minute_time_data.go.Response`
- `func:proto/get_quotes_list.go.NewGetQuotes`
- `func:proto/get_quotes_list.go.NewGetQuotesList`
- `method:proto/get_quotes_list.go.BuildRequest`
- `method:proto/get_quotes_list.go.ParseResponse`
- `method:proto/get_quotes_list.go.Response`
- `method:proto/get_quotes_list.go.BuildRequest`
- `method:proto/get_quotes_list.go.ParseResponse`
- `method:proto/get_quotes_list.go.Response`
- `func:proto/get_security_bars.go.NewGetSecurityBars`
- `method:proto/get_security_bars.go.BuildRequest`
- `method:proto/get_security_bars.go.ParseResponse`
- `method:proto/get_security_bars.go.Response`
- `method:proto/get_security_bars.go.GetRisePrice`
- `method:proto/get_security_bars.go.GetRiseRate`
- `func:proto/get_security_count.go.NewGetSecurityCount`
- `method:proto/get_security_count.go.BuildRequest`
- `method:proto/get_security_count.go.ParseResponse`
- `method:proto/get_security_count.go.Response`
- `func:proto/get_security_list.go.NewGetSecurityList`
- `method:proto/get_security_list.go.BuildRequest`
- `method:proto/get_security_list.go.ParseResponse`
- `method:proto/get_security_list.go.Response`
- `func:proto/get_security_quotes.go.NewGetSecurityQuotes`
- `method:proto/get_security_quotes.go.BuildRequest`
- `method:proto/get_security_quotes.go.ParseResponse`
- `method:proto/get_security_quotes.go.Response`
- ...

### proto-deferred

- ...

### client-m1

- ...

### client-deferred

- ...

## Regeneration

```bash
cd rust/tools && go run ./cmd/rustport inventory -out ../parity/inventory.json
cargo run -p xtask -- status
cargo run -p xtask -- check
```

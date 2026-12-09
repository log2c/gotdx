# gotdx Rust Parity Status

- Module: `github.com/bensema/gotdx`
- Inventory Go version: `go1.27.0`
- Inventory git commit: `c01a48c3d3da60c1242b8a6ef86c72e018ac5483`
- Protocol fixtures: `25`

## Families

| Family | Status | Go symbols | Rust-matched | Coverage | Reason |
| --- | --- | ---: | ---: | ---: | --- |
| types | ported | 237 | 237 | 100.0% |  |
| proto-main | partial | 252 | 236 | 93.7% | M1/M2 main-market codecs; file/block/experimental types remain in shared files. |
| proto-m2 | ported | 54 | 54 | 100.0% | M2 auction/rank/unusual/sampling/encrypted/old-list/history-orders codecs; chart-sampling live fixture unavailable on tested hosts. |
| proto-deferred | deferred | 395 | 156 | 39.5% | Ex/MAC/file/block/experimental protocols are scheduled for later milestones. |
| client-m1 | partial | 149 | 81 | 54.4% | M1 pool/guard/execute + main-market low/high-level methods; remaining methods are M2-M5. |
| client-deferred | deferred | 358 | 10 | 2.8% | Ex/MAC/file/block/ICFQS/cache and experimental clients are scheduled for later milestones. |

## Deferred / missing symbols (first 80)


### proto-main

- `func:proto/get_index_bars.go.FixKlineTimeIndexBar`
- `method:proto/get_index_bars.go.GetRisePrice`
- `method:proto/get_index_bars.go.GetRiseRate`
- `method:proto/get_security_bars.go.GetRisePrice`
- `method:proto/get_security_bars.go.GetRiseRate`
- `type:proto/proto.go.RequestBuilder`
- `type:proto/proto.go.ResponseParser`
- `func:proto/util.go.GetPrice`
- `func:proto/util.go.GetTime`
- `func:proto/util.go.Int`
- `func:proto/util.go.Int64`
- `func:proto/util.go.Reverse`
- `func:proto/util.go.Uint16`
- `func:proto/util.go.Uint32`
- `func:proto/util.go.Uint64`
- `func:proto/util.go.Utf8ToGbk`

### proto-deferred

- `func:proto/ex_board.go.NewExGetBoardList`
- `type:proto/ex_board.go.ExBoardListItem`
- `type:proto/ex_board.go.ExGetBoardList`
- `type:proto/ex_board.go.ExGetBoardListReply`
- `type:proto/ex_board.go.ExGetBoardListRequest`
- `func:proto/ex_chart.go.NewExGetChartSampling`
- `func:proto/ex_chart.go.NewExGetHistoryTickChart`
- `func:proto/ex_chart.go.NewExGetTickChart`
- `type:proto/ex_chart.go.ExGetChartSampling`
- `type:proto/ex_chart.go.ExGetChartSamplingReply`
- `type:proto/ex_chart.go.ExGetChartSamplingRequest`
- `type:proto/ex_chart.go.ExGetHistoryTickChart`
- `type:proto/ex_chart.go.ExGetHistoryTickChartReply`
- `type:proto/ex_chart.go.ExGetHistoryTickChartRequest`
- `type:proto/ex_chart.go.ExGetTickChart`
- `type:proto/ex_chart.go.ExGetTickChartReply`
- `type:proto/ex_chart.go.ExGetTickChartRequest`
- `type:proto/ex_chart.go.ExTickChartData`
- `func:proto/ex_file.go.NewExDownloadFile`
- `func:proto/ex_file.go.NewExGetFileMeta`
- `func:proto/ex_file.go.NewExGetTable`
- `func:proto/ex_file.go.NewExGetTableDetail`
- `type:proto/ex_file.go.ExDownloadFile`
- `type:proto/ex_file.go.ExDownloadFileRequest`
- `type:proto/ex_file.go.ExGetFileMeta`
- `type:proto/ex_file.go.ExGetTable`
- `type:proto/ex_file.go.ExGetTableChunk`
- `type:proto/ex_file.go.ExGetTableChunkReply`
- `type:proto/ex_file.go.ExGetTableChunkRequest`
- `type:proto/ex_file.go.ExGetTableDetail`
- `func:proto/ex_kline.go.NewExGetHistoryTransaction`
- `func:proto/ex_kline.go.NewExGetKLine`
- `method:proto/ex_kline.go.GetRisePrice`
- `method:proto/ex_kline.go.GetRiseRate`
- `type:proto/ex_kline.go.ExGetHistoryTransaction`
- `type:proto/ex_kline.go.ExGetHistoryTransactionReply`
- `type:proto/ex_kline.go.ExGetHistoryTransactionRequest`
- `type:proto/ex_kline.go.ExGetKLine`
- `type:proto/ex_kline.go.ExGetKLineReply`
- `type:proto/ex_kline.go.ExGetKLineRequest`
- `type:proto/ex_kline.go.ExHistoryTransactionItem`
- `type:proto/ex_kline.go.ExKLineItem`
- `func:proto/ex_list.go.NewExGetCategoryList`
- `func:proto/ex_list.go.NewExGetCount`
- `func:proto/ex_list.go.NewExGetList`
- `type:proto/ex_list.go.ExCategoryItem`
- `type:proto/ex_list.go.ExGetCategoryList`
- `type:proto/ex_list.go.ExGetCategoryListReply`
- `type:proto/ex_list.go.ExGetCount`
- `type:proto/ex_list.go.ExGetCountReply`
- `type:proto/ex_list.go.ExGetList`
- `type:proto/ex_list.go.ExGetListReply`
- `type:proto/ex_list.go.ExGetListRequest`
- `type:proto/ex_list.go.ExListItem`
- `func:proto/ex_quotes.go.NewExGetQuote`
- `func:proto/ex_quotes.go.NewExGetQuotes`
- `func:proto/ex_quotes.go.NewExGetQuotes2`
- `func:proto/ex_quotes.go.NewExGetQuotesList`
- `type:proto/ex_quotes.go.ExGetQuote`
- `type:proto/ex_quotes.go.ExGetQuoteReply`
- `type:proto/ex_quotes.go.ExGetQuoteRequest`
- `type:proto/ex_quotes.go.ExGetQuotes`
- `type:proto/ex_quotes.go.ExGetQuotes2`
- `type:proto/ex_quotes.go.ExGetQuotesList`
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

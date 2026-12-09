# gotdx Rust Parity Status

- Module: `github.com/bensema/gotdx`
- Inventory Go version: `go1.27.0`
- Inventory git commit: `c01a48c3d3da60c1242b8a6ef86c72e018ac5483`
- Protocol fixtures: `34`

## Families

| Family | Status | Go symbols | Rust-matched | Coverage | Reason |
| --- | --- | ---: | ---: | ---: | --- |
| types | ported | 237 | 237 | 100.0% |  |
| proto-main | partial | 252 | 236 | 93.7% | M1/M2 main-market codecs; file/block/experimental types remain in shared files. |
| proto-m2 | ported | 103 | 101 | 98.1% | M2 main-market codecs (auction/rank/unusual/encrypted/old-list/orders/files/server/offset/with-trans); chart-sampling live fixture unavailable on tested hosts. |
| proto-experimental | partial | 58 | 35 | 60.3% | Raw main protocols and Feature452 are ported; Ex experiment messages remain for M3. |
| proto-deferred | deferred | 288 | 114 | 39.6% | Ex/MAC/file/block/experimental protocols are scheduled for later milestones. |
| client-m1 | partial | 149 | 100 | 67.1% | M1 pool/guard/execute + main-market low/high-level methods; remaining methods are M2-M5. |
| client-deferred | deferred | 358 | 22 | 6.1% | Ex/MAC/file/block/ICFQS/cache and experimental clients are scheduled for later milestones. |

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

### proto-m2

- `type:proto/get_security_bars_offset.go.GetSecurityBarsOffsetReply`
- `type:proto/get_security_bars_offset.go.GetSecurityBarsOffsetRequest`

### proto-experimental

- `func:proto/experimental.go.NewExExperiment2487`
- `func:proto/experimental.go.NewExExperiment2488`
- `func:proto/experimental.go.NewExGetKLine2`
- `func:proto/experimental.go.NewExGetListExtra`
- `func:proto/experimental.go.NewExMapping2562`
- `type:proto/experimental.go.ExExperiment2487`
- `type:proto/experimental.go.ExExperiment2487Reply`
- `type:proto/experimental.go.ExExperiment2487Request`
- `type:proto/experimental.go.ExExperiment2488`
- `type:proto/experimental.go.ExExperiment2488Item`
- `type:proto/experimental.go.ExExperiment2488Reply`
- `type:proto/experimental.go.ExExperiment2488Request`
- `type:proto/experimental.go.ExExtraListItem`
- `type:proto/experimental.go.ExGetKLine2`
- `type:proto/experimental.go.ExGetKLine2Reply`
- `type:proto/experimental.go.ExGetKLine2Request`
- `type:proto/experimental.go.ExGetListExtra`
- `type:proto/experimental.go.ExGetListExtraReply`
- `type:proto/experimental.go.ExGetListExtraRequest`
- `type:proto/experimental.go.ExMapping2562`
- `type:proto/experimental.go.ExMapping2562Item`
- `type:proto/experimental.go.ExMapping2562Reply`
- `type:proto/experimental.go.ExMapping2562Request`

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

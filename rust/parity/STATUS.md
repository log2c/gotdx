# gotdx Rust Parity Status

- Module: `github.com/bensema/gotdx`
- Inventory Go version: `go1.27.0`
- Inventory git commit: `c01a48c3d3da60c1242b8a6ef86c72e018ac5483`
- Protocol fixtures: `43`

## Families

| Family | Status | Go symbols | Rust-matched | Coverage | Reason |
| --- | --- | ---: | ---: | ---: | --- |
| types | ported | 237 | 237 | 100.0% |  |
| proto-main | partial | 252 | 236 | 93.7% | M1/M2 main-market codecs; file/block/experimental types remain in shared files. |
| proto-m2 | ported | 103 | 101 | 98.1% | M2 main-market codecs (auction/rank/unusual/encrypted/old-list/orders/files/server/offset/with-trans); chart-sampling live fixture unavailable on tested hosts. |
| proto-experimental | partial | 58 | 58 | 100.0% | Raw main protocols and Feature452 are ported; Ex experiment messages remain for M3. |
| proto-ex | partial | 130 | 123 | 94.6% | Ex codecs ported with representative live fixtures; full Ex fixture matrix still pending. |
| proto-mac | partial | 151 | 149 | 98.7% | MAC codecs ported with representative live fixtures; full MAC fixture matrix still pending. |
| proto-deferred | deferred | 7 | 3 | 42.9% | Ex/MAC/file/block/experimental protocols are scheduled for later milestones. |
| client-m1 | partial | 149 | 119 | 79.9% | M1 pool/guard/execute + main-market low/high-level methods; remaining methods are M2-M5. |
| client-ex | partial | 37 | 33 | 89.2% | Ex low/high methods ported; Goods helpers still depend on MAC pieces. |
| client-mac | partial | 266 | 245 | 92.1% | Core MAC client methods ported; advanced filters/bitmap helpers and file pagination pending. |
| client-files | partial | 19 | 18 | 94.7% | F10/file/block/table helpers ported; some aggregation edge cases and futures calendar remain. |
| client-icfqs | partial | 31 | 7 | 22.6% | ICFQS HTTP raw methods ported behind the `icfqs` feature; table formatting helpers included. |
| client-subscribe | partial | 5 | 4 | 80.0% | Polling Subscriber ported; key-merging multiple handlers per key is simplified. |
| client-deferred | deferred | 0 | 0 | 100.0% | Ex/MAC/file/block/ICFQS/cache and experimental clients are scheduled for later milestones. |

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

### proto-ex

- `func:proto/ex_file.go.NewExGetTable`
- `func:proto/ex_file.go.NewExGetTableDetail`
- `type:proto/ex_file.go.ExGetTable`
- `type:proto/ex_file.go.ExGetTableChunk`
- `type:proto/ex_file.go.ExGetTableDetail`
- `method:proto/ex_kline.go.GetRisePrice`
- `method:proto/ex_kline.go.GetRiseRate`

### proto-mac

- `method:proto/mac_symbol_bars.go.GetRisePrice`
- `method:proto/mac_symbol_bars.go.GetRiseRate`

### proto-deferred

- `func:proto/hello2.go.NewHello2`
- `type:proto/hello2.go.Hello2`
- `type:proto/hello2.go.Hello2Reply`
- `type:proto/hello2.go.Hello2Request`

### client-m1

- `method:client.go.ConnectEx`
- `method:client_guard.go.Do`
- `var:client_guard.go.ErrCircuitOpen`
- `var:client_helpers.go.ErrMarketCodeCount`
- `method:client_quote.go.GetClient264B`
- `method:client_quote.go.GetClient26AC`
- `method:client_quote.go.GetClient26AD`
- `method:client_quote.go.GetClient26AE`
- `method:client_quote.go.GetClient26B1`
- `method:client_quote.go.GetHistoryTickChart`
- `method:client_quote.go.GetTodoB`
- `method:client_quote.go.GetTodoFDE`
- `method:client_unified.go.StockKLine930`
- `var:hosts.go.ErrNoReachableHosts`
- `func:options.go.WithEmptyNodeSwitchDisabled`
- `func:options.go.WithExTCPAddress`
- `func:options.go.WithExTCPAddressPool`
- `func:options.go.WithFuturesCalendarPath`
- `func:options.go.WithGuardConfig`
- `func:options.go.WithGuardDisabled`
- `func:options.go.WithMacExTCPAddress`
- `func:options.go.WithMacExTCPAddressPool`
- `func:options.go.WithMacTCPAddress`
- `func:options.go.WithMacTCPAddressPool`
- `func:options.go.WithPoolSize`
- `func:options.go.WithSingleConnectionMode`
- `func:options.go.WithTCPAddress`
- `func:options.go.WithTCPAddressPool`
- `func:options.go.WithTimeoutSec`
- `type:options.go.Option`

### client-ex

- `method:client_exquote.go.ExGetTable`
- `method:client_exquote.go.ExGetTableDetail`
- `const:client_goods.go.DefaultGoodsHistoryTransactionCount`
- `const:client_goods.go.MaxGoodsVarietiesCount`

### client-mac

- `const:client_mac.go.DefaultMACAuctionCount`
- `const:client_mac.go.DefaultMACAuctionPage`
- `const:client_mac.go.DefaultMACBoardListCount`
- `const:client_mac.go.DefaultMACBoardPageSize`
- `const:client_mac.go.DefaultMACBoardStockCount`
- `const:client_mac.go.DefaultMACBoardStockPage`
- `const:client_mac.go.DefaultMACKLineOffsetCount`
- `const:client_mac.go.DefaultMACMarketMonitorCount`
- `const:client_mac.go.DefaultMACMarketMonitorPage`
- `const:client_mac.go.DefaultMACSymbolBarsCount`
- `const:client_mac.go.DefaultMACSymbolBarsPage`
- `const:client_mac.go.DefaultMACTransactionsCount`
- `const:client_mac.go.DefaultMACTransactionsPage`
- `method:client_mac.go.ConnectMAC`
- `method:client_mac.go.GetMACBoardMembersQuotesDynamicWithFilter`
- ...

### client-files

- ...

### client-icfqs

- ...

### client-subscribe

- ...

## Regeneration

```bash
cd rust/tools && go run ./cmd/rustport inventory -out ../parity/inventory.json
cargo run -p xtask -- status
cargo run -p xtask -- check
```

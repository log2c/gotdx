//! High-level `Stock*` methods with decimal-point correction and turnover.

use std::collections::{HashMap, HashSet};

use gotdx_proto::protocols::{
    AuctionData, CompanyCategory, EncryptedQuoteItem, GetFinanceInfoReply, GetHistoryOrdersReply,
    GetIndexBarsReply, GetIndexInfoReply, GetQuotesListReply, GetQuotesReply, GetSecurityBarsReply,
    GetSecurityQuotesReply, GetTopBoardReply, GetTransactionDataReply, GetVolumeProfileReply,
    HistoryMinuteTimeData, HistoryOrderData, HistoryTransactionData, MinuteTimeData, QuoteListItem,
    Security, SecurityBar, SecurityQuote, TransactionData, UnusualData, XDXRItem,
};

use crate::client::Client;
use crate::error::Result;

type Key = (u8, String);

/// One F10 section.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CompanyInfoSection {
    pub name: String,
    pub content: String,
}

/// Aggregated F10 response.
#[derive(Debug, Clone, Default)]
pub struct CompanyInfoBundle {
    pub sections: Vec<CompanyInfoSection>,
    pub xdxr: Vec<XDXRItem>,
    pub finance: Option<GetFinanceInfoReply>,
}

impl Client {
    /// Returns the market security count.
    pub async fn stock_count(&self, market: u8) -> Result<u16> {
        Ok(self.get_security_count(market).await?.count)
    }

    async fn load_decimal_map(&self, keys: &[Key]) -> HashMap<Key, i8> {
        let mut out = HashMap::with_capacity(keys.len());
        let mut missing_markets = HashSet::new();
        {
            let cache = self
                .inner()
                .decimal
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            for key in keys {
                if key.1.is_empty() {
                    continue;
                }
                if let Some(decimal) = cache.points.get(key) {
                    out.insert(key.clone(), *decimal);
                } else if !cache.loaded.contains(&key.0) {
                    missing_markets.insert(key.0);
                }
            }
        }
        for market in missing_markets {
            self.load_decimal_market(market).await;
        }
        {
            let cache = self
                .inner()
                .decimal
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            for key in keys {
                if key.1.is_empty() || out.contains_key(key) {
                    continue;
                }
                if let Some(decimal) = cache.points.get(key) {
                    out.insert(key.clone(), *decimal);
                }
            }
        }
        out
    }

    async fn load_decimal_market(&self, market: u8) {
        if self
            .inner()
            .decimal
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .loaded
            .contains(&market)
        {
            return;
        }
        let page_size = u32::from(gotdx_types::constants::DefaultSecurityListCount);
        let mut start = 0u32;
        loop {
            let reply = match self.get_security_list_range(market, start, page_size).await {
                Ok(reply) => reply,
                Err(_) => return,
            };
            {
                let mut cache = self
                    .inner()
                    .decimal
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                for item in &reply.list {
                    if item.code.is_empty() {
                        continue;
                    }
                    cache
                        .points
                        .insert((market, item.code.clone()), item.decimal_point);
                }
            }
            if reply.list.is_empty() || u32::from(reply.count) < page_size {
                break;
            }
            start = start.saturating_add(page_size);
        }
        self.inner()
            .decimal
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .loaded
            .insert(market);
    }

    async fn load_float_shares_map(&self, keys: &[Key]) -> HashMap<Key, f64> {
        let mut out = HashMap::with_capacity(keys.len());
        let mut seen = HashSet::with_capacity(keys.len());
        for key in keys {
            if key.1.is_empty() || !seen.insert(key.clone()) {
                continue;
            }
            if let Ok(finance) = self.get_finance_info(key.0, &key.1).await {
                if finance.float_shares > 0.0 {
                    out.insert(key.clone(), f64::from(finance.float_shares));
                }
            }
        }
        out
    }

    /// Returns one page of securities (no decimal/turnover adjustment needed).
    pub async fn stock_list(&self, market: u8, start: u32, count: u32) -> Result<Vec<Security>> {
        Ok(self
            .get_security_list_range(market, start, count)
            .await?
            .list)
    }

    /// Returns all securities of a market, paging until a short page.
    pub async fn stock_all(&self, market: u8) -> Result<Vec<Security>> {
        let mut out = Vec::new();
        let page_size = 1000u32;
        let mut start = 0u32;
        loop {
            let reply = self
                .get_security_list_range(market, start, page_size)
                .await?;
            let count = reply.count;
            out.extend(reply.list);
            if u32::from(count) < page_size {
                break;
            }
            start = start.saturating_add(page_size);
        }
        Ok(out)
    }

    /// Detailed five-level quotes with decimal and turnover correction.
    pub async fn stock_quotes_detail(
        &self,
        markets: &[u8],
        codes: &[&str],
    ) -> Result<Vec<SecurityQuote>> {
        let reply = self.get_security_quotes(markets, codes).await?;
        let keys: Vec<Key> = markets
            .iter()
            .copied()
            .zip(codes.iter().copied())
            .filter(|(_, code)| !code.is_empty())
            .map(|(market, code)| (market, code.to_string()))
            .collect();
        let decimals = self.load_decimal_map(&keys).await;
        let shares = self.load_float_shares_map(&keys).await;
        let mut list = reply.list;
        apply_decimal_to_security_quotes(&mut list, &decimals);
        apply_turnover_to_security_quotes(&mut list, &shares);
        Ok(list)
    }

    /// Sorted quote list with decimal and turnover correction.
    pub async fn stock_quotes_list(
        &self,
        category: u8,
        start: u16,
        count: u16,
        sort_type: u16,
        reverse: bool,
        filter: u16,
    ) -> Result<Vec<QuoteListItem>> {
        let reply = self
            .get_quotes_list(category, start, count, sort_type, reverse, filter)
            .await?;
        decorate_quote_list(self, reply.list).await
    }

    /// Batch quote snapshots with decimal and turnover correction.
    pub async fn stock_quotes(&self, markets: &[u8], codes: &[&str]) -> Result<Vec<QuoteListItem>> {
        let reply = self.get_quotes(markets, codes).await?;
        decorate_quote_list(self, reply.list).await
    }

    /// Daily/period K-lines with turnover correction.
    #[allow(clippy::too_many_arguments)]
    pub async fn stock_kline(
        &self,
        category: u16,
        market: u8,
        code: &str,
        start: u16,
        count: u16,
        times: u16,
        adjust: u16,
    ) -> Result<Vec<SecurityBar>> {
        let reply = self
            .get_kline(category, market, code, start, count, times, adjust)
            .await?;
        let mut list = reply.list;
        apply_turnover_to_bars(
            &mut list,
            self.load_float_shares_map(&[(market, code.to_string())])
                .await
                .get(&(market, code.to_string()))
                .copied()
                .unwrap_or(0.0),
        );
        Ok(list)
    }

    /// Fetches K-lines until the predicate returns true, then returns the
    /// collected prefix (newest page first, matching Go `StockFullKLine`).
    #[allow(clippy::too_many_arguments)]
    pub async fn stock_full_kline_until<F>(
        &self,
        category: u16,
        market: u8,
        code: &str,
        times: u16,
        adjust: u16,
        mut predicate: F,
    ) -> Result<Vec<SecurityBar>>
    where
        F: FnMut(&SecurityBar) -> bool,
    {
        let mut collected: Vec<SecurityBar> = Vec::new();
        let page = 20u16;
        let mut start = 0u16;
        loop {
            let reply = self
                .get_kline(category, market, code, start, page, times, adjust)
                .await?;
            let count = reply.count;
            let list = reply.list;
            let mut hit = None;
            for index in (0..list.len()).rev() {
                if predicate(&list[index]) {
                    hit = Some(index);
                    break;
                }
            }
            if let Some(index) = hit {
                let mut merged = list[index..].to_vec();
                merged.extend(collected);
                apply_turnover_to_bars(
                    &mut merged,
                    self.load_float_shares_map(&[(market, code.to_string())])
                        .await
                        .get(&(market, code.to_string()))
                        .copied()
                        .unwrap_or(0.0),
                );
                return Ok(merged);
            }
            let mut merged = list;
            merged.extend(collected);
            collected = merged;
            if count < page {
                break;
            }
            start = start.saturating_add(page);
        }
        apply_turnover_to_bars(
            &mut collected,
            self.load_float_shares_map(&[(market, code.to_string())])
                .await
                .get(&(market, code.to_string()))
                .copied()
                .unwrap_or(0.0),
        );
        Ok(collected)
    }

    /// Today's tick chart.
    pub async fn stock_tick_chart(
        &self,
        market: u8,
        code: &str,
        start: u16,
        count: u16,
    ) -> Result<Vec<MinuteTimeData>> {
        Ok(self.get_tick_chart(market, code, start, count).await?.list)
    }

    /// Historical tick chart.
    pub async fn stock_history_tick_chart(
        &self,
        date: u32,
        market: u8,
        code: &str,
    ) -> Result<Vec<HistoryMinuteTimeData>> {
        Ok(self
            .get_history_minute_time_data(date, market, code)
            .await?
            .list)
    }

    /// Today's transactions for a page.
    pub async fn stock_transaction(
        &self,
        market: u8,
        code: &str,
        start: u16,
        count: u16,
    ) -> Result<Vec<TransactionData>> {
        Ok(self
            .get_transaction_data(market, code, start, count)
            .await?
            .list)
    }

    /// Today's full transactions, newest page prepended.
    pub async fn stock_full_transaction(
        &self,
        market: u8,
        code: &str,
    ) -> Result<Vec<TransactionData>> {
        let page = 600u16;
        let mut out = Vec::new();
        let mut start = 0u16;
        loop {
            let reply = self.get_transaction_data(market, code, start, page).await?;
            let count = reply.count;
            let mut merged = reply.list;
            merged.extend(out);
            out = merged;
            if count < page {
                break;
            }
            start = start.saturating_add(page);
        }
        Ok(out)
    }

    /// Historical transactions for a page.
    pub async fn stock_history_transaction(
        &self,
        date: u32,
        market: u8,
        code: &str,
        start: u16,
        count: u16,
    ) -> Result<Vec<HistoryTransactionData>> {
        Ok(self
            .get_history_transaction_data(date, market, code, start, count)
            .await?
            .list)
    }

    /// Historical full transactions, newest page prepended.
    pub async fn stock_history_full_transaction(
        &self,
        date: u32,
        market: u8,
        code: &str,
    ) -> Result<Vec<HistoryTransactionData>> {
        let page = 600u16;
        let mut out = Vec::new();
        let mut start = 0u16;
        loop {
            let reply = self
                .get_history_transaction_data(date, market, code, start, page)
                .await?;
            let count = reply.count;
            let mut merged = reply.list;
            merged.extend(out);
            out = merged;
            if count < page {
                break;
            }
            start = start.saturating_add(page);
        }
        Ok(out)
    }

    /// Index info.
    pub async fn stock_index_info(&self, market: u8, code: &str) -> Result<GetIndexInfoReply> {
        self.get_index_info(market, code).await
    }

    /// Index momentum values.
    pub async fn stock_index_momentum(&self, market: u8, code: &str) -> Result<Vec<i64>> {
        Ok(self.get_index_momentum(market, code).await?.values)
    }

    /// Volume profile with turnover correction.
    pub async fn stock_volume_profile(
        &self,
        market: u8,
        code: &str,
    ) -> Result<GetVolumeProfileReply> {
        let mut reply = self.get_volume_profile(market, code).await?;
        if let Some(shares) = self
            .load_float_shares_map(&[(market, code.to_string())])
            .await
            .get(&(market, code.to_string()))
            .copied()
        {
            if shares > 0.0 {
                reply.turnover = round2(reply.vol as f64 * 10000.0 / shares);
            }
        }
        Ok(reply)
    }

    /// Returns F10 categories for one security.
    pub async fn stock_company_categories(
        &self,
        market: u8,
        code: &str,
    ) -> Result<Vec<CompanyCategory>> {
        Ok(self.get_company_categories(market, code).await?.categories)
    }

    /// Aggregated F10 bundle: sections (hard error on any failure), plus
    /// best-effort XDXR and finance data.
    pub async fn stock_f10(&self, market: u8, code: &str) -> Result<CompanyInfoBundle> {
        let categories = self.get_company_categories(market, code).await?;
        let mut sections = Vec::with_capacity(categories.categories.len());
        for category in &categories.categories {
            let content = self
                .get_company_content(
                    market,
                    code,
                    &category.filename,
                    category.start,
                    category.length,
                )
                .await?;
            sections.push(CompanyInfoSection {
                name: category.name.clone(),
                content: content.content,
            });
        }
        let xdxr = self
            .get_xdxr_info(market, code)
            .await
            .map(|reply| reply.list)
            .unwrap_or_default();
        let finance = self.get_finance_info(market, code).await.ok();
        Ok(CompanyInfoBundle {
            sections,
            xdxr,
            finance,
        })
    }

    /// Returns dividend / share-change history.
    pub async fn stock_xdxr(&self, market: u8, code: &str) -> Result<Vec<XDXRItem>> {
        Ok(self.get_xdxr_info(market, code).await?.list)
    }

    /// Auction records for one page.
    pub async fn stock_auction(
        &self,
        market: u8,
        code: &str,
        start: u32,
        count: u32,
    ) -> Result<Vec<AuctionData>> {
        Ok(self.get_auction(market, code, start, count).await?.list)
    }

    /// All auction records, newest page prepended.
    pub async fn stock_full_auction(&self, market: u8, code: &str) -> Result<Vec<AuctionData>> {
        let page = 50u32;
        let mut out = Vec::new();
        let mut start = 0u32;
        loop {
            let reply = self.get_auction(market, code, start, page).await?;
            let count = reply.count;
            let mut merged = reply.list;
            merged.extend(out);
            out = merged;
            if u32::from(count) < page {
                break;
            }
            start = start.saturating_add(page);
        }
        Ok(out)
    }

    /// Top-board rankings.
    pub async fn stock_top_board(&self, category: u8, size: u8) -> Result<GetTopBoardReply> {
        self.get_top_board(category, size).await
    }

    /// Unusual-event monitoring list.
    pub async fn stock_unusual(
        &self,
        market: u8,
        start: u32,
        count: u32,
    ) -> Result<Vec<UnusualData>> {
        Ok(self.get_unusual(market, start, count).await?.list)
    }

    /// Chart-sampling price curve.
    pub async fn stock_chart_sampling(&self, market: u8, code: &str) -> Result<Vec<f64>> {
        Ok(self.get_chart_sampling(market, code).await?.prices)
    }

    /// Encrypted quote snapshots.
    pub async fn stock_quotes_encrypt(
        &self,
        markets: &[u8],
        codes: &[&str],
    ) -> Result<Vec<EncryptedQuoteItem>> {
        Ok(self.get_quotes_encrypt(markets, codes).await?.list)
    }

    /// Old-format security list.
    pub async fn stock_list_old(&self, market: u8, start: u16) -> Result<Vec<Security>> {
        Ok(self.get_security_list_old(market, start).await?.list)
    }

    /// Historical order-book levels.
    pub async fn stock_history_orders(
        &self,
        date: u32,
        market: u8,
        code: &str,
    ) -> Result<GetHistoryOrdersReply> {
        self.get_history_orders(date, market, code).await
    }

    /// Historical order-book levels as a list.
    pub async fn stock_history_orders_list(
        &self,
        date: u32,
        market: u8,
        code: &str,
    ) -> Result<Vec<HistoryOrderData>> {
        Ok(self.get_history_orders(date, market, code).await?.list)
    }

    /// Returns K-line data with turnover (no 09:30 reconstruction yet).
    pub async fn stock_full_kline(
        &self,
        category: u16,
        market: u8,
        code: &str,
        times: u16,
        adjust: u16,
    ) -> Result<Vec<SecurityBar>> {
        self.stock_full_kline_until(category, market, code, times, adjust, |_| false)
            .await
    }

    /// Returns index bars for a page.
    pub async fn stock_index_bars(
        &self,
        category: u16,
        market: u8,
        code: &str,
        start: u16,
        count: u16,
    ) -> Result<GetIndexBarsReply> {
        self.get_index_bars(category, market, code, start, count)
            .await
    }

    /// Alias returning the detailed quote list.
    pub async fn stock_quotes_detail_raw(
        &self,
        markets: &[u8],
        codes: &[&str],
    ) -> Result<GetSecurityQuotesReply> {
        self.get_security_quotes(markets, codes).await
    }

    /// Alias returning the sorted quote-list reply.
    pub async fn stock_quotes_list_raw(
        &self,
        category: u8,
        start: u16,
        count: u16,
        sort_type: u16,
        reverse: bool,
        filter: u16,
    ) -> Result<GetQuotesListReply> {
        self.get_quotes_list(category, start, count, sort_type, reverse, filter)
            .await
    }

    /// Alias returning the batch quote reply.
    pub async fn stock_quotes_raw(&self, markets: &[u8], codes: &[&str]) -> Result<GetQuotesReply> {
        self.get_quotes(markets, codes).await
    }

    /// Alias returning the K-line reply.
    #[allow(clippy::too_many_arguments)]
    pub async fn stock_kline_raw(
        &self,
        category: u16,
        market: u8,
        code: &str,
        start: u16,
        count: u16,
        times: u16,
        adjust: u16,
    ) -> Result<GetSecurityBarsReply> {
        self.get_kline(category, market, code, start, count, times, adjust)
            .await
    }

    /// Alias returning today's transaction reply.
    pub async fn stock_transaction_raw(
        &self,
        market: u8,
        code: &str,
        start: u16,
        count: u16,
    ) -> Result<GetTransactionDataReply> {
        self.get_transaction_data(market, code, start, count).await
    }
}

async fn decorate_quote_list(
    client: &Client,
    mut list: Vec<QuoteListItem>,
) -> Result<Vec<QuoteListItem>> {
    let keys: Vec<Key> = list
        .iter()
        .map(|item| (item.market, item.code.clone()))
        .collect();
    let decimals = client.load_decimal_map(&keys).await;
    let shares = client.load_float_shares_map(&keys).await;
    apply_decimal_to_quote_list(&mut list, &decimals);
    apply_turnover_to_quote_list(&mut list, &shares);
    Ok(list)
}

fn decimal_price_factor(decimal: i8, current_divisor: f64) -> f64 {
    if !(0..=8).contains(&decimal) {
        return 1.0;
    }
    let divisor = 10f64.powi(i32::from(decimal));
    if divisor == 0.0 {
        return 1.0;
    }
    current_divisor / divisor
}

fn apply_decimal_to_security_quotes(items: &mut [SecurityQuote], decimals: &HashMap<Key, i8>) {
    for item in items.iter_mut() {
        let Some(decimal) = decimals.get(&(item.market, item.code.clone())) else {
            continue;
        };
        let factor = decimal_price_factor(*decimal, 100.0);
        if factor == 1.0 {
            continue;
        }
        item.close *= factor;
        item.price *= factor;
        item.pre_close *= factor;
        item.open *= factor;
        item.high *= factor;
        item.low *= factor;
        item.neg_price *= factor;
        for level in &mut item.bid_levels {
            level.price *= factor;
        }
        for level in &mut item.ask_levels {
            level.price *= factor;
        }
        item.bid1 *= factor;
        item.bid2 *= factor;
        item.bid3 *= factor;
        item.bid4 *= factor;
        item.bid5 *= factor;
        item.ask1 *= factor;
        item.ask2 *= factor;
        item.ask3 *= factor;
        item.ask4 *= factor;
        item.ask5 *= factor;
    }
}

fn apply_decimal_to_quote_list(items: &mut [QuoteListItem], decimals: &HashMap<Key, i8>) {
    for item in items.iter_mut() {
        let Some(decimal) = decimals.get(&(item.market, item.code.clone())) else {
            continue;
        };
        let factor = decimal_price_factor(*decimal, 100.0);
        if factor == 1.0 {
            continue;
        }
        item.close *= factor;
        item.price *= factor;
        item.pre_close *= factor;
        item.open *= factor;
        item.high *= factor;
        item.low *= factor;
        item.neg_price *= factor;
        for level in &mut item.bid_levels {
            level.price *= factor;
        }
        for level in &mut item.ask_levels {
            level.price *= factor;
        }
    }
}

fn apply_turnover_to_security_quotes(items: &mut [SecurityQuote], shares: &HashMap<Key, f64>) {
    for item in items.iter_mut() {
        if let Some(float_shares) = shares.get(&(item.market, item.code.clone())) {
            if *float_shares > 0.0 {
                item.turnover = round2(item.vol as f64 * 10000.0 / float_shares);
            }
        }
    }
}

fn apply_turnover_to_quote_list(items: &mut [QuoteListItem], shares: &HashMap<Key, f64>) {
    for item in items.iter_mut() {
        if let Some(float_shares) = shares.get(&(item.market, item.code.clone())) {
            if *float_shares > 0.0 {
                item.turnover = round2(item.vol as f64 * 10000.0 / float_shares);
            }
        }
    }
}

fn apply_turnover_to_bars(items: &mut [SecurityBar], float_shares: f64) {
    if float_shares <= 0.0 {
        return;
    }
    for item in items.iter_mut() {
        item.turnover = round2(item.vol * 100.0 / float_shares);
    }
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

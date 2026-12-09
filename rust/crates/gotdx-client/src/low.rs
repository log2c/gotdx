//! Low-level `Get*` protocol methods on [`crate::Client`].

use gotdx_proto::protocols::{
    GetFinanceInfo, GetFinanceInfoRequest, GetQuotes, GetQuotesList, GetQuotesListRequest,
    GetQuotesRequest, GetSecurityBars, GetSecurityBarsRequest, GetSecurityCount,
    GetSecurityCountRequest, GetSecurityList, GetSecurityListRequest, GetSecurityQuotes,
    GetSecurityQuotesRequest, GetTransactionData, GetTransactionDataRequest,
};
use gotdx_proto::protocols::{
    GetHistoryMinuteTimeData, GetHistoryMinuteTimeDataRequest, GetHistoryTransactionData,
    GetHistoryTransactionDataRequest, GetIndexBars, GetIndexBarsRequest, GetIndexInfo,
    GetIndexInfoRequest, GetIndexMomentum, GetIndexMomentumRequest, GetMinuteTimeData,
    GetMinuteTimeDataRequest, GetVolumeProfile, GetVolumeProfileRequest,
};

use crate::client::Client;
use crate::error::Result;

impl Client {
    /// Low-level security count query.
    pub async fn get_security_count(
        &self,
        market: u8,
    ) -> Result<gotdx_proto::protocols::GetSecurityCountReply> {
        self.ensure_connected().await?;
        let protocol = GetSecurityCount::new(GetSecurityCountRequest {
            market: u16::from(market),
            date: 0,
        });
        self.execute(&protocol).await
    }

    /// Low-level paginated security list query.
    pub async fn get_security_list_range(
        &self,
        market: u8,
        start: u32,
        count: u32,
    ) -> Result<gotdx_proto::protocols::GetSecurityListReply> {
        self.ensure_connected().await?;
        let protocol = GetSecurityList::new(GetSecurityListRequest {
            market: u16::from(market),
            start,
            count,
            zero: 0,
        });
        self.execute(&protocol).await
    }

    /// Low-level five-level quote query.
    pub async fn get_security_quotes(
        &self,
        markets: &[u8],
        codes: &[&str],
    ) -> Result<gotdx_proto::protocols::GetSecurityQuotesReply> {
        self.ensure_connected().await?;
        let stock_list = build_stocks(markets, codes)?;
        let protocol = GetSecurityQuotes::new(GetSecurityQuotesRequest { stock_list });
        self.execute(&protocol).await
    }

    /// Alias of [`Client::get_security_quotes`], matching Go `GetQuotesDetail`.
    pub async fn get_quotes_detail(
        &self,
        markets: &[u8],
        codes: &[&str],
    ) -> Result<gotdx_proto::protocols::GetSecurityQuotesReply> {
        self.get_security_quotes(markets, codes).await
    }

    /// Low-level sorted quote list.
    pub async fn get_quotes_list(
        &self,
        category: u8,
        start: u16,
        count: u16,
        sort_type: u16,
        reverse: bool,
        filter: u16,
    ) -> Result<gotdx_proto::protocols::GetQuotesListReply> {
        self.ensure_connected().await?;
        let protocol = GetQuotesList::new(GetQuotesListRequest {
            category: u16::from(category),
            sort_type,
            start,
            count,
            sort_reverse: if reverse { 1 } else { 0 },
            mode: 5,
            filter,
            one: 1,
            zero: 0,
        });
        self.execute(&protocol).await
    }

    /// Low-level batch quote snapshot list.
    pub async fn get_quotes(
        &self,
        markets: &[u8],
        codes: &[&str],
    ) -> Result<gotdx_proto::protocols::GetQuotesReply> {
        self.ensure_connected().await?;
        let stocks = build_stocks(markets, codes)?;
        let protocol = GetQuotes::new(GetQuotesRequest { stocks });
        self.execute(&protocol).await
    }

    /// Low-level K-line query.
    #[allow(clippy::too_many_arguments)]
    pub async fn get_kline(
        &self,
        category: u16,
        market: u8,
        code: &str,
        start: u16,
        count: u16,
        times: u16,
        adjust: u16,
    ) -> Result<gotdx_proto::protocols::GetSecurityBarsReply> {
        self.ensure_connected().await?;
        let protocol = GetSecurityBars::new(GetSecurityBarsRequest {
            market: u16::from(market),
            code: gotdx_proto::protocols::code6(code),
            category,
            times,
            start,
            count,
            adjust,
            reserved: [0; 8],
        });
        self.execute(&protocol).await
    }

    /// Low-level index K-line query.
    #[allow(clippy::too_many_arguments)]
    pub async fn get_index_bars(
        &self,
        category: u16,
        market: u8,
        code: &str,
        start: u16,
        count: u16,
    ) -> Result<gotdx_proto::protocols::GetIndexBarsReply> {
        self.ensure_connected().await?;
        let protocol = GetIndexBars::new(GetIndexBarsRequest {
            market: u16::from(market),
            code: gotdx_proto::protocols::code6(code),
            category,
            times: 1,
            start,
            count,
            adjust: 0,
            reserved: [0; 8],
        });
        self.execute(&protocol).await
    }

    /// Low-level today's minute/tick data.
    pub async fn get_minute_time_data(
        &self,
        market: u8,
        code: &str,
    ) -> Result<gotdx_proto::protocols::GetMinuteTimeDataReply> {
        self.ensure_connected().await?;
        let protocol = GetMinuteTimeData::new(GetMinuteTimeDataRequest {
            market: u16::from(market),
            code: gotdx_proto::protocols::code6(code),
            start: 0,
            count: gotdx_types::constants::DefaultTickChartCount,
        });
        self.execute(&protocol).await
    }

    /// Low-level paginated tick chart.
    pub async fn get_tick_chart(
        &self,
        market: u8,
        code: &str,
        start: u16,
        count: u16,
    ) -> Result<gotdx_proto::protocols::GetMinuteTimeDataReply> {
        self.ensure_connected().await?;
        let protocol = GetMinuteTimeData::new(GetMinuteTimeDataRequest {
            market: u16::from(market),
            code: gotdx_proto::protocols::code6(code),
            start,
            count,
        });
        self.execute(&protocol).await
    }

    /// Low-level historical minute/tick chart.
    pub async fn get_history_minute_time_data(
        &self,
        date: u32,
        market: u8,
        code: &str,
    ) -> Result<gotdx_proto::protocols::GetHistoryMinuteTimeDataReply> {
        self.ensure_connected().await?;
        let protocol = GetHistoryMinuteTimeData::new(GetHistoryMinuteTimeDataRequest {
            date: date as i32,
            market,
            code: gotdx_proto::protocols::code6(code),
        });
        self.execute(&protocol).await
    }

    /// Low-level today's transactions.
    pub async fn get_transaction_data(
        &self,
        market: u8,
        code: &str,
        start: u16,
        count: u16,
    ) -> Result<gotdx_proto::protocols::GetTransactionDataReply> {
        self.ensure_connected().await?;
        let protocol = GetTransactionData::new(GetTransactionDataRequest {
            market: u16::from(market),
            code: gotdx_proto::protocols::code6(code),
            start,
            count,
        });
        self.execute(&protocol).await
    }

    /// Low-level historical transactions.
    pub async fn get_history_transaction_data(
        &self,
        date: u32,
        market: u8,
        code: &str,
        start: u16,
        count: u16,
    ) -> Result<gotdx_proto::protocols::GetHistoryTransactionDataReply> {
        self.ensure_connected().await?;
        let protocol = GetHistoryTransactionData::new(GetHistoryTransactionDataRequest {
            date,
            market: u16::from(market),
            code: gotdx_proto::protocols::code6(code),
            start,
            count,
        });
        self.execute(&protocol).await
    }

    /// Low-level index info.
    pub async fn get_index_info(
        &self,
        market: u8,
        code: &str,
    ) -> Result<gotdx_proto::protocols::GetIndexInfoReply> {
        self.ensure_connected().await?;
        let protocol = GetIndexInfo::new(GetIndexInfoRequest {
            market: u16::from(market),
            code: gotdx_proto::protocols::code6(code),
            zero: 0,
        });
        self.execute(&protocol).await
    }

    /// Low-level index momentum.
    pub async fn get_index_momentum(
        &self,
        market: u8,
        code: &str,
    ) -> Result<gotdx_proto::protocols::GetIndexMomentumReply> {
        self.ensure_connected().await?;
        let protocol = GetIndexMomentum::new(GetIndexMomentumRequest {
            market: u16::from(market),
            code: gotdx_proto::protocols::code6(code),
        });
        self.execute(&protocol).await
    }

    /// Low-level volume profile.
    pub async fn get_volume_profile(
        &self,
        market: u8,
        code: &str,
    ) -> Result<gotdx_proto::protocols::GetVolumeProfileReply> {
        self.ensure_connected().await?;
        let protocol = GetVolumeProfile::new(GetVolumeProfileRequest {
            market: u16::from(market),
            code: gotdx_proto::protocols::code6(code),
        });
        self.execute(&protocol).await
    }

    /// Low-level finance info (used for turnover).
    pub async fn get_finance_info(
        &self,
        market: u8,
        code: &str,
    ) -> Result<gotdx_proto::protocols::GetFinanceInfoReply> {
        self.ensure_connected().await?;
        let protocol = GetFinanceInfo::new(GetFinanceInfoRequest {
            one: 1,
            market,
            code: gotdx_proto::protocols::code6(code),
        });
        self.execute(&protocol).await
    }
}

pub(crate) fn build_stocks(
    markets: &[u8],
    codes: &[&str],
) -> Result<Vec<gotdx_proto::protocols::Stock>> {
    if markets.len() != codes.len() {
        return Err(crate::Error::MarketCodeCount);
    }
    Ok(markets
        .iter()
        .copied()
        .zip(codes.iter().copied())
        .map(|(market, code)| gotdx_proto::protocols::Stock {
            market,
            code: code.to_string(),
        })
        .collect())
}

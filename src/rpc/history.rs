use crate::{models::*, types::ClientError, ws_client::WsClient};
pub struct HistoryNamespace<'a> {
    pub ws_client: &'a WsClient,
}
impl<'a> HistoryNamespace<'a> {
    pub fn new(ws_client: &'a WsClient) -> Self {
        Self { ws_client }
    }
    pub async fn get_deposit_history(
        &self,
        params: GetDepositHistoryRequest,
    ) -> Result<DepositHistoryResult, ClientError> {
        self.ws_client.send_rpc("private/get_deposit_history", &params).await
    }
    pub async fn get_erc20_transfer_history(
        &self,
        params: GetErc20TransferHistoryRequest,
    ) -> Result<TransferHistoryResult, ClientError> {
        self.ws_client.send_rpc("private/get_erc20_transfer_history", &params).await
    }
    pub async fn get_funding_history(
        &self,
        params: GetFundingHistoryRequest,
    ) -> Result<PerpSettlementHistoryResponse, ClientError> {
        self.ws_client.send_rpc("private/get_funding_history", &params).await
    }
    pub async fn get_interest_history(
        &self,
        params: GetInterestHistoryRequest,
    ) -> Result<InterestHistoryResult, ClientError> {
        self.ws_client.send_rpc("private/get_interest_history", &params).await
    }
    pub async fn get_option_settlement_history(
        &self,
        params: GetOptionSettlementHistoryParams,
    ) -> Result<OptionSettlementHistoryResponse, ClientError> {
        self.ws_client.send_rpc("private/get_option_settlement_history", &params).await
    }
    pub async fn get_order_history(
        &self,
        params: GetOrderHistoryRequest,
    ) -> Result<PaginatedOrdersResult, ClientError> {
        self.ws_client.send_rpc("private/get_order_history", &params).await
    }
    pub async fn get_trade_history(
        &self,
        params: GetTradeHistoryRequest,
    ) -> Result<PaginatedTradesResult, ClientError> {
        self.ws_client.send_rpc("private/get_trade_history", &params).await
    }
    pub async fn get_withdrawal_history(
        &self,
        params: GetWithdrawalHistoryRequest,
    ) -> Result<WithdrawalHistoryResult, ClientError> {
        self.ws_client.send_rpc("private/get_withdrawal_history", &params).await
    }
}

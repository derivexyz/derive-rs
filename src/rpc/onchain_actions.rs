use crate::{models::*, types::ClientError, ws_client::WsClient};
pub struct OnchainActionsNamespace<'a> {
    pub ws_client: &'a WsClient,
}
impl<'a> OnchainActionsNamespace<'a> {
    pub fn new(ws_client: &'a WsClient) -> Self {
        Self { ws_client }
    }
    pub async fn get_withdraw_addresses(
        &self,
        params: GetWithdrawAddressesParams,
    ) -> Result<GetWithdrawAddressesResult, ClientError> {
        self.ws_client.send_rpc("private/get_withdraw_addresses", &params).await
    }
    pub async fn register_bridge_deposit(
        &self,
        params: RegisterBridgeDepositParams,
    ) -> Result<PendingDepositBridgeOrigin, ClientError> {
        self.ws_client.send_rpc("private/register_bridge_deposit", &params).await
    }
    pub async fn register_withdraw_address(
        &self,
        params: RegisterWithdrawAddressParams,
    ) -> Result<RegisterWithdrawAddressResult, ClientError> {
        self.ws_client.send_rpc("private/register_withdraw_address", &params).await
    }
    pub async fn get_onchain_action_history(
        &self,
        params: GetOnchainActionHistoryParams,
    ) -> Result<GetOnchainActionHistoryResponse, ClientError> {
        self.ws_client.send_rpc("public/get_onchain_action_history", &params).await
    }
    pub async fn get_pending_deposits(
        &self,
        params: GetPendingDepositsParams,
    ) -> Result<GetPendingDepositsResult, ClientError> {
        self.ws_client.send_rpc("public/get_pending_deposits", &params).await
    }
    pub async fn register_deposit_address(
        &self,
        params: RegisterDepositAddressParams,
    ) -> Result<RegisterDepositAddressResult, ClientError> {
        self.ws_client.send_rpc("public/register_deposit_address", &params).await
    }
}

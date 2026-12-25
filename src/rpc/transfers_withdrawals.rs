use crate::{models::*, types::ClientError, ws_client::WsClient};
pub struct TransfersWithdrawalsNamespace<'a> {
    pub ws_client: &'a WsClient,
}
impl<'a> TransfersWithdrawalsNamespace<'a> {
    pub fn new(ws_client: &'a WsClient) -> Self {
        Self { ws_client }
    }
    pub async fn transfer_positions(
        &self,
        params: TransferPositionsRequest,
    ) -> Result<TransferPositionsResponse, ClientError> {
        self.ws_client.send_rpc("private/transfer_positions", &params).await
    }
    pub async fn transfer_positions_debug(
        &self,
        params: TransferPositionsRequest,
    ) -> Result<TransferPositionsDebugResponse, ClientError> {
        self.ws_client.send_rpc("private/transfer_positions_debug", &params).await
    }
    pub async fn transfer_spot(
        &self,
        params: PrivateTransferSpotRequest,
    ) -> Result<PrivateTransferSpotResponse, ClientError> {
        self.ws_client.send_rpc("private/transfer_spot", &params).await
    }
    pub async fn transfer_spot_debug(
        &self,
        params: PrivateTransferSpotRequest,
    ) -> Result<TransferSpotDebugResponse, ClientError> {
        self.ws_client.send_rpc("private/transfer_spot_debug", &params).await
    }
    pub async fn transfer_spot_external(
        &self,
        params: PrivateTransferSpotExternalRequest,
    ) -> Result<PrivateTransferSpotExternalResponse, ClientError> {
        self.ws_client.send_rpc("private/transfer_spot_external", &params).await
    }
    pub async fn transfer_spot_external_debug(
        &self,
        params: PrivateTransferSpotExternalRequest,
    ) -> Result<TransferSpotExternalDebugResponse, ClientError> {
        self.ws_client.send_rpc("private/transfer_spot_external_debug", &params).await
    }
    pub async fn update_whitelisted_recipients(
        &self,
        params: UpdateWhitelistedRecipientsRequest,
    ) -> Result<UpdateWhitelistedRecipientsResponse, ClientError> {
        self.ws_client.send_rpc("private/update_whitelisted_recipients", &params).await
    }
    pub async fn update_whitelisted_recipients_debug(
        &self,
        params: UpdateWhitelistedRecipientsRequest,
    ) -> Result<UpdateWhitelistedRecipientsDebugResponse, ClientError> {
        self.ws_client
            .send_rpc("private/update_whitelisted_recipients_debug", &params)
            .await
    }
    pub async fn withdraw(
        &self,
        params: PrivateWithdrawRequest,
    ) -> Result<PrivateWithdrawResponse, ClientError> {
        self.ws_client.send_rpc("private/withdraw", &params).await
    }
}

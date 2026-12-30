use crate::{models::*, types::ClientError, ws_client::WsClient};
pub struct MarketMakerProtectionNamespace<'a> {
    pub ws_client: &'a WsClient,
}
impl<'a> MarketMakerProtectionNamespace<'a> {
    pub fn new(ws_client: &'a WsClient) -> Self {
        Self { ws_client }
    }
    pub async fn get_mmp_config(
        &self,
        params: MmpScopeRequest,
    ) -> Result<Vec<MmpConfigResult>, ClientError> {
        self.ws_client.send_rpc("private/get_mmp_config", &params).await
    }
    pub async fn reset_mmp(
        &self,
        params: MmpScopeRequest,
    ) -> Result<ResetMmpResponse, ClientError> {
        self.ws_client.send_rpc("private/reset_mmp", &params).await
    }
    pub async fn set_mmp_config(
        &self,
        params: SetMmpConfigRequest,
    ) -> Result<SetMmpConfigResponse, ClientError> {
        self.ws_client.send_rpc("private/set_mmp_config", &params).await
    }
}

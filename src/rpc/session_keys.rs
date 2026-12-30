use crate::{models::*, types::ClientError, ws_client::WsClient};
pub struct SessionKeysNamespace<'a> {
    pub ws_client: &'a WsClient,
}
impl<'a> SessionKeysNamespace<'a> {
    pub fn new(ws_client: &'a WsClient) -> Self {
        Self { ws_client }
    }
    pub async fn edit_session_key(
        &self,
        params: EditSessionKeyRequest,
    ) -> Result<SessionKey, ClientError> {
        self.ws_client.send_rpc("private/edit_session_key", &params).await
    }
    pub async fn register_session_key_pin(
        &self,
        params: RegisterSessionKeyPinRequest,
    ) -> Result<PrivateRegisterSessionKeyPinResponse, ClientError> {
        self.ws_client.send_rpc("private/register_session_key_pin", &params).await
    }
    pub async fn register_session_key_pin(
        &self,
        params: RegisterSessionKeyPinRequest,
    ) -> Result<PrivateRegisterSessionKeyPinResponse, ClientError> {
        let params_json = serde_json::to_value(&params)?;
        self.ws_client.send_rpc("private/register_session_key_pin", params_json).await
    }
    pub async fn session_keys(
        &self,
        params: SessionKeysRequest,
    ) -> Result<PrivateSessionKeysResponse, ClientError> {
        self.ws_client.send_rpc("private/session_keys", &params).await
    }
    pub async fn set_session_key(
        &self,
        params: SetSessionKeyRequest,
    ) -> Result<PrivateSetSessionKeyResponse, ClientError> {
        self.ws_client.send_rpc("private/set_session_key", &params).await
    }
    pub async fn set_session_key_debug(
        &self,
        params: SetSessionKeyRequest,
    ) -> Result<SetSessionKeyDebugResponse, ClientError> {
        self.ws_client.send_rpc("private/set_session_key_debug", &params).await
    }
    pub async fn get_wallets_from_session_key(
        &self,
        params: GetWalletsFromSessionKeyRequest,
    ) -> Result<PublicGetWalletsFromSessionKeyResponse, ClientError> {
        self.ws_client.send_rpc("public/get_wallets_from_session_key", &params).await
    }
    pub async fn unlock_session_key_pin(
        &self,
        params: UnlockSessionKeyPinRequest,
    ) -> Result<PublicUnlockSessionKeyPinResponse, ClientError> {
        self.ws_client.send_rpc("public/unlock_session_key_pin", &params).await
    }
    pub async fn unlock_session_key_pin(
        &self,
        params: UnlockSessionKeyPinRequest,
    ) -> Result<PublicUnlockSessionKeyPinResponse, ClientError> {
        let params_json = serde_json::to_value(&params)?;
        self.ws_client.send_rpc("public/unlock_session_key_pin", params_json).await
    }
}

use crate::{models::*, types::ClientError, ws_client::WsClient};
pub struct SubaccountsNamespace<'a> {
    pub ws_client: &'a WsClient,
}
impl<'a> SubaccountsNamespace<'a> {
    pub fn new(ws_client: &'a WsClient) -> Self {
        Self { ws_client }
    }
    pub async fn change_subaccount_label(
        &self,
        params: ChangeSubaccountLabelRequest,
    ) -> Result<PrivateChangeSubaccountLabelResponse, ClientError> {
        self.ws_client.send_rpc("private/change_subaccount_label", &params).await
    }
    pub async fn delete_subaccount(
        &self,
        params: DeleteSubaccountRequest,
    ) -> Result<DeleteSubaccountResponse, ClientError> {
        self.ws_client.send_rpc("private/delete_subaccount", &params).await
    }
    pub async fn get_all_portfolios(
        &self,
        params: GetAllPortfoliosRequest,
    ) -> Result<Vec<Subaccount>, ClientError> {
        self.ws_client.send_rpc("private/get_all_portfolios", &params).await
    }
    pub async fn get_collaterals(
        &self,
        params: GetCollateralsRequest,
    ) -> Result<PrivateGetCollateralsResponse, ClientError> {
        self.ws_client.send_rpc("private/get_collaterals", &params).await
    }
    pub async fn get_margin(
        &self,
        params: PrivateGetMarginRequest,
    ) -> Result<GetMarginResponse, ClientError> {
        self.ws_client.send_rpc("private/get_margin", &params).await
    }
    pub async fn get_positions(
        &self,
        params: GetPositionsRequest,
    ) -> Result<PrivateGetPositionsResponse, ClientError> {
        self.ws_client.send_rpc("private/get_positions", &params).await
    }
    pub async fn get_subaccount(
        &self,
        params: GetSubaccountRequest,
    ) -> Result<Subaccount, ClientError> {
        self.ws_client.send_rpc("private/get_subaccount", &params).await
    }
    pub async fn get_subaccounts(
        &self,
        params: GetSubaccountsRequest,
    ) -> Result<PrivateGetSubaccountsResponse, ClientError> {
        self.ws_client.send_rpc("private/get_subaccounts", &params).await
    }
    pub async fn public_get_margin(
        &self,
        params: PublicGetMarginRequest,
    ) -> Result<GetMarginResponse, ClientError> {
        self.ws_client.send_rpc("public/get_margin", &params).await
    }
    pub async fn public_get_subaccounts(
        &self,
        params: PublicGetSubaccountsRequest,
    ) -> Result<PrivateGetSubaccountsResponse, ClientError> {
        self.ws_client.send_rpc("public/get_subaccounts", &params).await
    }
    pub async fn get_wallet(
        &self,
        params: PublicGetWalletRequest,
    ) -> Result<PublicGetWalletResponse, ClientError> {
        self.ws_client.send_rpc("public/get_wallet", &params).await
    }
}

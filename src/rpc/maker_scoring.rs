use crate::{models::*, types::ClientError, ws_client::WsClient};
pub struct MakerScoringNamespace<'a> {
    pub ws_client: &'a WsClient,
}
impl<'a> MakerScoringNamespace<'a> {
    pub fn new(ws_client: &'a WsClient) -> Self {
        Self { ws_client }
    }
    pub async fn get_maker_program_scores(
        &self,
        params: GetMakerProgramScoresParams,
    ) -> Result<GetMakerProgramScoresResponse, ClientError> {
        self.ws_client.send_rpc("public/get_maker_program_scores", &params).await
    }
    pub async fn get_maker_programs(
        &self,
        params: GetMakerProgramsParams,
    ) -> Result<Vec<ProgramResponse>, ClientError> {
        self.ws_client.send_rpc("public/get_maker_programs", &params).await
    }
}

use crate::{models::*, types::ClientError, ws_client::WsClient};
pub struct RfqNamespace<'a> {
    pub ws_client: &'a WsClient,
}
impl<'a> RfqNamespace<'a> {
    pub fn new(ws_client: &'a WsClient) -> Self {
        Self { ws_client }
    }
    pub async fn accept_block_proposal(
        &self,
        params: AcceptBlockProposalRequest,
    ) -> Result<BlockProposalResultPublic, ClientError> {
        self.ws_client.send_rpc("private/accept_block_proposal", &params).await
    }
    pub async fn cancel_batch_quotes(
        &self,
        params: CancelBatchQuotesRequest,
    ) -> Result<CancelBatchResult, ClientError> {
        self.ws_client.send_rpc("private/cancel_batch_quotes", &params).await
    }
    pub async fn cancel_batch_rfqs(
        &self,
        params: CancelBatchRfqsRequest,
    ) -> Result<CancelBatchRfqsResponse, ClientError> {
        self.ws_client.send_rpc("private/cancel_batch_rfqs", &params).await
    }
    pub async fn cancel_block_proposal(
        &self,
        params: CancelBlockProposalRequest,
    ) -> Result<BlockProposalPrivateResponse, ClientError> {
        self.ws_client.send_rpc("private/cancel_block_proposal", &params).await
    }
    pub async fn cancel_quote(
        &self,
        params: CancelQuoteRequest,
    ) -> Result<Quote, ClientError> {
        self.ws_client.send_rpc("private/cancel_quote", &params).await
    }
    pub async fn cancel_rfq(
        &self,
        params: CancelRfqRequest,
    ) -> Result<CancelRfqResponse, ClientError> {
        self.ws_client.send_rpc("private/cancel_rfq", &params).await
    }
    pub async fn execute_block_trade(
        &self,
        params: ExecuteBlockTradeRequest,
    ) -> Result<BlockTradeExecuteResponse, ClientError> {
        self.ws_client.send_rpc("private/execute_block_trade", &params).await
    }
    pub async fn execute_quote(
        &self,
        params: ExecuteQuoteRequest,
    ) -> Result<QuoteExecuteResponse, ClientError> {
        self.ws_client.send_rpc("private/execute_quote", &params).await
    }
    pub async fn get_block_proposals(
        &self,
        params: GetBlockProposalsRequest,
    ) -> Result<BlockProposalGetResponse, ClientError> {
        self.ws_client.send_rpc("private/get_block_proposals", &params).await
    }
    pub async fn get_block_trade(
        &self,
        params: GetBlockTradeRequest,
    ) -> Result<BlockTradeHistoryResponse, ClientError> {
        self.ws_client.send_rpc("private/get_block_trade", &params).await
    }
    pub async fn get_block_trades(
        &self,
        params: GetBlockTradesRequest,
    ) -> Result<PaginatedBlockTradesResult, ClientError> {
        self.ws_client.send_rpc("private/get_block_trades", &params).await
    }
    pub async fn get_maker_rfq_history(
        &self,
        params: GetMakerRfqHistoryRequest,
    ) -> Result<RfqPollResponse, ClientError> {
        self.ws_client.send_rpc("private/get_maker_rfq_history", &params).await
    }
    pub async fn get_quotes(
        &self,
        params: GetQuotesRequest,
    ) -> Result<QuoteGetResponse, ClientError> {
        self.ws_client.send_rpc("private/get_quotes", &params).await
    }
    pub async fn get_rfq_limit(
        &self,
        params: GetRfqLimitRequest,
    ) -> Result<RfqLimitResponse, ClientError> {
        self.ws_client.send_rpc("private/get_rfq_limit", &params).await
    }
    pub async fn get_rfqs(
        &self,
        params: GetRfqsRequest,
    ) -> Result<RfqGetResponse, ClientError> {
        self.ws_client.send_rpc("private/get_rfqs", &params).await
    }
    pub async fn invalidate_block_trade_signature(
        &self,
        params: InvalidateBlockTradeSignatureRequest,
    ) -> Result<InvalidateBlockTradeSignatureResponse, ClientError> {
        self.ws_client
            .send_rpc("private/invalidate_block_trade_signature", &params)
            .await
    }
    pub async fn poll_quotes(
        &self,
        params: PollQuotesRequest,
    ) -> Result<QuotePollResponse, ClientError> {
        self.ws_client.send_rpc("private/poll_quotes", &params).await
    }
    pub async fn poll_rfqs(
        &self,
        params: PollRfqsRequest,
    ) -> Result<RfqPollResponse, ClientError> {
        self.ws_client.send_rpc("private/poll_rfqs", &params).await
    }
    pub async fn replace_quote(
        &self,
        params: ReplaceQuoteRequest,
    ) -> Result<QuoteReplaceResponse, ClientError> {
        self.ws_client.send_rpc("private/replace_quote", &params).await
    }
    pub async fn rfq_get_best_quote(
        &self,
        params: RfqGetBestQuoteRequest,
    ) -> Result<RfqGetBestQuoteResponse, ClientError> {
        self.ws_client.send_rpc("private/rfq_get_best_quote", &params).await
    }
    pub async fn send_block_proposal(
        &self,
        params: SendBlockProposalRequest,
    ) -> Result<BlockProposalPrivateResponse, ClientError> {
        self.ws_client.send_rpc("private/send_block_proposal", &params).await
    }
    pub async fn send_quote(
        &self,
        params: SendQuoteRequest,
    ) -> Result<Quote, ClientError> {
        self.ws_client.send_rpc("private/send_quote", &params).await
    }
    pub async fn send_rfq(&self, params: SendRfqRequest) -> Result<Rfq, ClientError> {
        self.ws_client.send_rpc("private/send_rfq", &params).await
    }
    pub async fn simulate_block_trade(
        &self,
        params: SimulateBlockTradeRequest,
    ) -> Result<BlockTradeSideCheckResponse, ClientError> {
        self.ws_client.send_rpc("private/simulate_block_trade", &params).await
    }
    pub async fn verify_block_trade(
        &self,
        params: VerifyBlockTradeRequest,
    ) -> Result<BlockTradeSideCheckResponse, ClientError> {
        self.ws_client.send_rpc("private/verify_block_trade", &params).await
    }
    pub async fn execute_quote_debug(
        &self,
        params: PublicExecuteQuoteDebugRequest,
    ) -> Result<QuoteExecuteDebugResult, ClientError> {
        self.ws_client.send_rpc("public/execute_quote_debug", &params).await
    }
    pub async fn get_block_proposal(
        &self,
        params: PublicGetBlockProposalRequest,
    ) -> Result<BlockProposalResultPublic, ClientError> {
        self.ws_client.send_rpc("public/get_block_proposal", &params).await
    }
    pub async fn public_get_block_proposals(
        &self,
        params: PublicGetBlockProposalsRequest,
    ) -> Result<BlockProposalGetPublicResponse, ClientError> {
        self.ws_client.send_rpc("public/get_block_proposals", &params).await
    }
    pub async fn send_quote_debug(
        &self,
        params: PublicSendQuoteDebugRequest,
    ) -> Result<QuoteSendDebugResult, ClientError> {
        self.ws_client.send_rpc("public/send_quote_debug", &params).await
    }
}

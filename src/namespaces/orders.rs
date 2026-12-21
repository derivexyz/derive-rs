use alloy::{primitives::Address, signers::local::PrivateKeySigner};
use bigdecimal::BigDecimal;

use crate::{
    actions::{
        ActionData, ModuleType, OrderArgs, ReplaceArgs, TradeData, validate_batch_len,
        validate_batch_order,
    },
    models::{
        BatchCancelRequest, BatchOrderRequest, BatchOrderResponse, CancelOrderRequest, Direction,
        GetOrderRequest, Order, OrderCreatedResponse, ReplaceOrderRequest, ReplaceOrderResponse,
    },
    types::ClientError,
    utils::snap_to_instrument_grid,
    ws_client::WsClient,
};

/// Everything a signed order needs bar the instrument, resolved once per call so a batch does
/// not repeat it per order.
struct SigningContext {
    subaccount_id: u64,
    signer: PrivateKeySigner,
    derive_wallet: Address,
}

pub struct OrdersNamespace<'a> {
    pub ws_client: &'a WsClient,
}
impl<'a> OrdersNamespace<'a> {
    fn subaccount_id(&self) -> Result<u64, ClientError> {
        self.ws_client
            .subaccount_id
            .ok_or_else(|| ClientError::InvalidOrder("client has no subaccount_id".to_string()))
    }

    /// Resolves the signing context, or names what is missing. These used to be `unwrap`s and
    /// `expect`s, which took the caller's task down rather than failing the order.
    fn signing_context(&self) -> Result<SigningContext, ClientError> {
        let derive_wallet = self.ws_client.derive_wallet.as_ref().ok_or_else(|| {
            ClientError::InvalidOrder("client has no derive wallet address".to_string())
        })?;
        Ok(SigningContext {
            subaccount_id: self.subaccount_id()?,
            signer: self
                .ws_client
                .wallet
                .clone()
                .ok_or_else(|| ClientError::InvalidOrder("client has no wallet".to_string()))?,
            derive_wallet: derive_wallet.parse().map_err(|e| {
                ClientError::InvalidOrder(format!(
                    "derive wallet {derive_wallet} is not an address: {e}"
                ))
            })?,
        })
    }

    /// Snaps price and amount to the instrument's grid and builds the unsigned trade action.
    fn trade_action(
        &self,
        ctx: &SigningContext,
        instrument_name: &str,
        limit_price: &BigDecimal,
        amount: &BigDecimal,
        direction: &Direction,
        signature_expiry_sec: Option<i64>,
    ) -> Result<(ActionData, BigDecimal, BigDecimal), ClientError> {
        let instrument = self
            .ws_client
            .instruments_cache
            .get(instrument_name)
            .ok_or_else(|| {
                ClientError::InvalidOrder(format!(
                    "Instrument {instrument_name} not found in cache"
                ))
            })?;
        let (rounded_price, rounded_amount) =
            snap_to_instrument_grid(&instrument, limit_price, amount)?;
        let trade_data = TradeData::new(
            &instrument,
            ctx.subaccount_id,
            &rounded_price,
            &rounded_amount,
            *direction == Direction::Buy,
        )?;
        let action = ActionData::new(
            trade_data,
            ctx.subaccount_id,
            ctx.signer.address(),
            &ctx.derive_wallet,
            &self.ws_client.environment,
            ModuleType::Trade,
        )?
        .with_expiry(signature_expiry_sec)?;
        Ok((action, rounded_price, rounded_amount))
    }

    fn sign_replace(
        &self,
        ctx: &SigningContext,
        args: ReplaceArgs,
    ) -> Result<ReplaceOrderRequest, ClientError> {
        let (action, price, amount) = self.trade_action(
            ctx,
            &args.instrument_name,
            &args.limit_price,
            &args.amount,
            &args.direction,
            args.signature_expiry_sec,
        )?;
        Ok(action.populate_replace_params(
            &ctx.signer,
            args,
            &self.ws_client.environment,
            price,
            amount,
        )?)
    }

    pub async fn place(&self, order_args: OrderArgs) -> Result<OrderCreatedResponse, ClientError> {
        let ctx = self.signing_context()?;
        let (action, price, amount) = self.trade_action(
            &ctx,
            &order_args.instrument_name,
            &order_args.limit_price,
            &order_args.amount,
            &order_args.direction,
            order_args.signature_expiry_sec,
        )?;
        let params = action.populate_order_params(
            &ctx.signer,
            order_args,
            &self.ws_client.environment,
            price,
            amount,
        )?;
        self.ws_client.rpc().orderbook().order(params).await
    }

    pub async fn replace(
        &self,
        replace_args: ReplaceArgs,
    ) -> Result<ReplaceOrderResponse, ClientError> {
        let ctx = self.signing_context()?;
        let params = self.sign_replace(&ctx, replace_args)?;
        self.ws_client.rpc().orderbook().replace(params).await
    }

    /// Places post-only limit orders in one `private/batch_order` request; an order with
    /// `order_id_to_cancel` or `nonce_to_cancel` replaces that order. The batch is refused
    /// locally if any order breaks the endpoint's rules. An `Ok` response can still hold
    /// rejected orders: check each result's `status`.
    pub async fn batch(&self, orders: Vec<ReplaceArgs>) -> Result<BatchOrderResponse, ClientError> {
        validate_batch_len(orders.len())?;
        for (index, args) in orders.iter().enumerate() {
            validate_batch_order(index, args)?;
        }
        let ctx = self.signing_context()?;
        let orders = orders
            .into_iter()
            .map(|args| {
                let mut params = self.sign_replace(&ctx, args)?;
                // The batch forbids these fields. Neither is in the signed hash, and absent
                // means false, so dropping them rather than sending `false` costs nothing.
                params.is_atomic_signing = None;
                params.reduce_only = None;
                Ok(params)
            })
            .collect::<Result<Vec<_>, ClientError>>()?;
        let params = BatchOrderRequest {
            cancels: Vec::new(),
            orders,
            subaccount_id: i64::try_from(ctx.subaccount_id).map_err(anyhow::Error::from)?,
        };
        self.ws_client.rpc().orderbook().batch_order(params).await
    }

    /// Cancels open orders of the client's subaccount in one `private/batch_order` request. A
    /// cancel of an order that is not open is rejected on its own without failing the rest:
    /// check each result's `status`.
    pub async fn batch_cancel(
        &self,
        cancels: Vec<BatchCancelRequest>,
    ) -> Result<BatchOrderResponse, ClientError> {
        validate_batch_len(cancels.len())?;
        let params = BatchOrderRequest {
            cancels,
            orders: Vec::new(),
            subaccount_id: i64::try_from(self.subaccount_id()?).map_err(anyhow::Error::from)?,
        };
        self.ws_client.rpc().orderbook().batch_order(params).await
    }

    pub async fn cancel_order(&self, params: CancelOrderRequest) -> Result<Order, ClientError> {
        self.ws_client.rpc().orderbook().cancel(params).await
    }

    pub async fn get_order(&self, order_id: String) -> Result<Order, ClientError> {
        let subaccount_id = self.subaccount_id()?;
        let params: GetOrderRequest = GetOrderRequest::builder()
            .order_id(order_id)
            .subaccount_id(subaccount_id)
            .try_into()?;
        self.ws_client.rpc().orderbook().get_order(params).await
    }

    // pub async fn cancel_all(&self) -> Result<ResultEnum, ClientError> {
    //     let params_json = serde_json::json!({
    //         "subaccount_id": self.ws_client.subaccount_id.unwrap(),
    //     });
    //     self.ws_client
    //         .send_rpc("private/cancel_all", params_json)
    //         .await
    // }

    // pub async fn cancel_by_label(
    //     &self,
    //     label: String,
    // ) -> Result<PrivateCancelByLabelResultSchema, ClientError> {
    //     let params_json = serde_json::json!({
    //         "label": label,
    //         "subaccount_id": self.ws_client.subaccount_id.unwrap(),
    //     });
    //     self.ws_client
    //         .send_rpc("private/cancel_by_label", params_json)
    //         .await
    // }
}

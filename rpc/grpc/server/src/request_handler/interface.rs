use super::method::{DropFn, Method, MethodTrait, RoutingPolicy};
use crate::{
    connection::Connection,
    connection_handler::ServerContext,
    error::{GrpcServerError, GrpcServerResult},
};
use nidether_grpc_core::{
    ops::NidetherdPayloadOps,
    protowire::{NidetherdRequest, NidetherdResponse},
};
use std::fmt::Debug;
use std::{collections::HashMap, sync::Arc};

pub type NidetherdMethod = Method<ServerContext, Connection, NidetherdRequest, NidetherdResponse>;
pub type DynNidetherdMethod = Arc<dyn MethodTrait<ServerContext, Connection, NidetherdRequest, NidetherdResponse>>;
pub type NidetherdDropFn = DropFn<NidetherdRequest, NidetherdResponse>;
pub type NidetherdRoutingPolicy = RoutingPolicy<NidetherdRequest, NidetherdResponse>;

/// An interface providing methods implementations and a fallback "not implemented" method
/// actually returning a message with a "not implemented" error.
///
/// The interface can provide a method clone for every [`NidetherdPayloadOps`] variant for later
/// processing of related requests.
///
/// It is also possible to directly let the interface itself process a request by invoking
/// the `call()` method.
pub struct Interface {
    server_ctx: ServerContext,
    methods: HashMap<NidetherdPayloadOps, DynNidetherdMethod>,
    method_not_implemented: DynNidetherdMethod,
}

impl Interface {
    pub fn new(server_ctx: ServerContext) -> Self {
        let method_not_implemented = Arc::new(Method::new(|_, _, nidetherd_request: NidetherdRequest| {
            Box::pin(async move {
                match nidetherd_request.payload {
                    Some(ref request) => Ok(NidetherdResponse {
                        id: nidetherd_request.id,
                        payload: Some(
                            NidetherdPayloadOps::from(request).to_error_response(GrpcServerError::MethodNotImplemented.into()),
                        ),
                    }),
                    None => Err(GrpcServerError::InvalidRequestPayload),
                }
            })
        }));
        Self { server_ctx, methods: Default::default(), method_not_implemented }
    }

    pub fn method(&mut self, op: NidetherdPayloadOps, method: NidetherdMethod) {
        let method: DynNidetherdMethod = Arc::new(method);
        if self.methods.insert(op, method).is_some() {
            panic!("RPC method {op:?} is declared multiple times")
        }
    }

    pub fn replace_method(&mut self, op: NidetherdPayloadOps, method: NidetherdMethod) {
        let method: DynNidetherdMethod = Arc::new(method);
        let _ = self.methods.insert(op, method);
    }

    pub fn set_method_properties(
        &mut self,
        op: NidetherdPayloadOps,
        tasks: usize,
        queue_size: usize,
        routing_policy: NidetherdRoutingPolicy,
    ) {
        self.methods.entry(op).and_modify(|x| {
            let method: Method<ServerContext, Connection, NidetherdRequest, NidetherdResponse> =
                Method::with_properties(x.method_fn(), tasks, queue_size, routing_policy);
            let method: Arc<dyn MethodTrait<ServerContext, Connection, NidetherdRequest, NidetherdResponse>> = Arc::new(method);
            *x = method;
        });
    }

    pub async fn call(
        &self,
        op: &NidetherdPayloadOps,
        connection: Connection,
        request: NidetherdRequest,
    ) -> GrpcServerResult<NidetherdResponse> {
        self.methods.get(op).unwrap_or(&self.method_not_implemented).call(self.server_ctx.clone(), connection, request).await
    }

    pub fn get_method(&self, op: &NidetherdPayloadOps) -> DynNidetherdMethod {
        self.methods.get(op).unwrap_or(&self.method_not_implemented).clone()
    }
}

impl Debug for Interface {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Interface").finish()
    }
}

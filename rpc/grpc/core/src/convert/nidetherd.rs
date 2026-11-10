use crate::protowire::{NidetherdRequest, NidetherdResponse, nidetherd_request};

impl From<nidetherd_request::Payload> for NidetherdRequest {
    fn from(item: nidetherd_request::Payload) -> Self {
        NidetherdRequest { id: 0, payload: Some(item) }
    }
}

impl AsRef<NidetherdRequest> for NidetherdRequest {
    fn as_ref(&self) -> &Self {
        self
    }
}

impl AsRef<NidetherdResponse> for NidetherdResponse {
    fn as_ref(&self) -> &Self {
        self
    }
}

pub mod nidetherd_request_convert {
    use crate::protowire::*;
    use nidether_rpc_core::{RpcError, RpcResult};

    impl_into_nidetherd_request!(Shutdown);
    impl_into_nidetherd_request!(SubmitBlock);
    impl_into_nidetherd_request!(GetBlockTemplate);
    impl_into_nidetherd_request!(GetBlock);
    impl_into_nidetherd_request!(GetInfo);

    impl_into_nidetherd_request!(GetCurrentNetwork);
    impl_into_nidetherd_request!(GetPeerAddresses);
    impl_into_nidetherd_request!(GetSink);
    impl_into_nidetherd_request!(GetMempoolEntry);
    impl_into_nidetherd_request!(GetMempoolEntries);
    impl_into_nidetherd_request!(GetConnectedPeerInfo);
    impl_into_nidetherd_request!(AddPeer);
    impl_into_nidetherd_request!(SubmitTransaction);
    impl_into_nidetherd_request!(SubmitTransactionReplacement);
    impl_into_nidetherd_request!(GetSubnetwork);
    impl_into_nidetherd_request!(GetVirtualChainFromBlock);
    impl_into_nidetherd_request!(GetBlocks);
    impl_into_nidetherd_request!(GetBlockCount);
    impl_into_nidetherd_request!(GetBlockDagInfo);
    impl_into_nidetherd_request!(ResolveFinalityConflict);
    impl_into_nidetherd_request!(GetHeaders);
    impl_into_nidetherd_request!(GetUtxosByAddresses);
    impl_into_nidetherd_request!(GetBalanceByAddress);
    impl_into_nidetherd_request!(GetBalancesByAddresses);
    impl_into_nidetherd_request!(GetSinkBlueScore);
    impl_into_nidetherd_request!(Ban);
    impl_into_nidetherd_request!(Unban);
    impl_into_nidetherd_request!(EstimateNetworkHashesPerSecond);
    impl_into_nidetherd_request!(GetMempoolEntriesByAddresses);
    impl_into_nidetherd_request!(GetCoinSupply);
    impl_into_nidetherd_request!(Ping);
    impl_into_nidetherd_request!(GetMetrics);
    impl_into_nidetherd_request!(GetConnections);
    impl_into_nidetherd_request!(GetSystemInfo);
    impl_into_nidetherd_request!(GetServerInfo);
    impl_into_nidetherd_request!(GetSyncStatus);
    impl_into_nidetherd_request!(GetDaaScoreTimestampEstimate);
    impl_into_nidetherd_request!(GetFeeEstimate);
    impl_into_nidetherd_request!(GetFeeEstimateExperimental);
    impl_into_nidetherd_request!(GetCurrentBlockColor);
    impl_into_nidetherd_request!(GetUtxoReturnAddress);
    impl_into_nidetherd_request!(GetVirtualChainFromBlockV2);
    impl_into_nidetherd_request!(GetTransactionsByAcceptingBlock);
    impl_into_nidetherd_request!(GetBlockRewardInfo);
    impl_into_nidetherd_request!(GetSeqCommitLaneProof);
    impl_into_nidetherd_request!(GetUtxosByAddressesV2);
    impl_into_nidetherd_request!(GetUtxosByCovenantIds);

    impl_into_nidetherd_request!(NotifyBlockAdded);
    impl_into_nidetherd_request!(NotifyNewBlockTemplate);
    impl_into_nidetherd_request!(NotifyUtxosChanged);
    impl_into_nidetherd_request!(NotifyPruningPointUtxoSetOverride);
    impl_into_nidetherd_request!(NotifyFinalityConflict);
    impl_into_nidetherd_request!(NotifyVirtualDaaScoreChanged);
    impl_into_nidetherd_request!(NotifyVirtualChainChanged);
    impl_into_nidetherd_request!(NotifySinkBlueScoreChanged);

    macro_rules! impl_into_nidetherd_request {
        ($name:tt) => {
            paste::paste! {
                impl_into_nidetherd_request_ex!(nidether_rpc_core::[<$name Request>],[<$name RequestMessage>],[<$name Request>]);
            }
        };
    }

    use impl_into_nidetherd_request;

    macro_rules! impl_into_nidetherd_request_ex {
        // ($($core_struct:ident)::+, $($protowire_struct:ident)::+, $($variant:ident)::+) => {
        ($core_struct:path, $protowire_struct:ident, $variant:ident) => {
            // ----------------------------------------------------------------------------
            // rpc_core to protowire
            // ----------------------------------------------------------------------------

            impl From<&$core_struct> for nidetherd_request::Payload {
                fn from(item: &$core_struct) -> Self {
                    Self::$variant(item.into())
                }
            }

            impl From<&$core_struct> for NidetherdRequest {
                fn from(item: &$core_struct) -> Self {
                    Self { id: 0, payload: Some(item.into()) }
                }
            }

            impl From<$core_struct> for nidetherd_request::Payload {
                fn from(item: $core_struct) -> Self {
                    Self::$variant((&item).into())
                }
            }

            impl From<$core_struct> for NidetherdRequest {
                fn from(item: $core_struct) -> Self {
                    Self { id: 0, payload: Some((&item).into()) }
                }
            }

            // ----------------------------------------------------------------------------
            // protowire to rpc_core
            // ----------------------------------------------------------------------------

            impl TryFrom<&nidetherd_request::Payload> for $core_struct {
                type Error = RpcError;
                fn try_from(item: &nidetherd_request::Payload) -> RpcResult<Self> {
                    if let nidetherd_request::Payload::$variant(request) = item {
                        request.try_into()
                    } else {
                        Err(RpcError::MissingRpcFieldError("Payload".to_string(), stringify!($variant).to_string()))
                    }
                }
            }

            impl TryFrom<&NidetherdRequest> for $core_struct {
                type Error = RpcError;
                fn try_from(item: &NidetherdRequest) -> RpcResult<Self> {
                    item.payload
                        .as_ref()
                        .ok_or(RpcError::MissingRpcFieldError("NidetherRequest".to_string(), "Payload".to_string()))?
                        .try_into()
                }
            }

            impl From<$protowire_struct> for NidetherdRequest {
                fn from(item: $protowire_struct) -> Self {
                    Self { id: 0, payload: Some(nidetherd_request::Payload::$variant(item)) }
                }
            }

            impl From<$protowire_struct> for nidetherd_request::Payload {
                fn from(item: $protowire_struct) -> Self {
                    nidetherd_request::Payload::$variant(item)
                }
            }
        };
    }
    use impl_into_nidetherd_request_ex;
}

pub mod nidetherd_response_convert {
    use crate::protowire::*;
    use nidether_rpc_core::{RpcError, RpcResult};

    impl_into_nidetherd_response!(Shutdown);
    impl_into_nidetherd_response!(SubmitBlock);
    impl_into_nidetherd_response!(GetBlockTemplate);
    impl_into_nidetherd_response!(GetBlock);
    impl_into_nidetherd_response!(GetInfo);
    impl_into_nidetherd_response!(GetCurrentNetwork);

    impl_into_nidetherd_response!(GetPeerAddresses);
    impl_into_nidetherd_response!(GetSink);
    impl_into_nidetherd_response!(GetMempoolEntry);
    impl_into_nidetherd_response!(GetMempoolEntries);
    impl_into_nidetherd_response!(GetConnectedPeerInfo);
    impl_into_nidetherd_response!(AddPeer);
    impl_into_nidetherd_response!(SubmitTransaction);
    impl_into_nidetherd_response!(SubmitTransactionReplacement);
    impl_into_nidetherd_response!(GetSubnetwork);
    impl_into_nidetherd_response!(GetVirtualChainFromBlock);
    impl_into_nidetherd_response!(GetBlocks);
    impl_into_nidetherd_response!(GetBlockCount);
    impl_into_nidetherd_response!(GetBlockDagInfo);
    impl_into_nidetherd_response!(ResolveFinalityConflict);
    impl_into_nidetherd_response!(GetHeaders);
    impl_into_nidetherd_response!(GetUtxosByAddresses);
    impl_into_nidetherd_response!(GetBalanceByAddress);
    impl_into_nidetherd_response!(GetBalancesByAddresses);
    impl_into_nidetherd_response!(GetSinkBlueScore);
    impl_into_nidetherd_response!(Ban);
    impl_into_nidetherd_response!(Unban);
    impl_into_nidetherd_response!(EstimateNetworkHashesPerSecond);
    impl_into_nidetherd_response!(GetMempoolEntriesByAddresses);
    impl_into_nidetherd_response!(GetCoinSupply);
    impl_into_nidetherd_response!(Ping);
    impl_into_nidetherd_response!(GetMetrics);
    impl_into_nidetherd_response!(GetConnections);
    impl_into_nidetherd_response!(GetSystemInfo);
    impl_into_nidetherd_response!(GetServerInfo);
    impl_into_nidetherd_response!(GetSyncStatus);
    impl_into_nidetherd_response!(GetDaaScoreTimestampEstimate);
    impl_into_nidetherd_response!(GetFeeEstimate);
    impl_into_nidetherd_response!(GetFeeEstimateExperimental);
    impl_into_nidetherd_response!(GetCurrentBlockColor);
    impl_into_nidetherd_response!(GetUtxoReturnAddress);
    impl_into_nidetherd_response!(GetVirtualChainFromBlockV2);
    impl_into_nidetherd_response!(GetTransactionsByAcceptingBlock);
    impl_into_nidetherd_response!(GetBlockRewardInfo);
    impl_into_nidetherd_response!(GetSeqCommitLaneProof);
    impl_into_nidetherd_response!(GetUtxosByAddressesV2);
    impl_into_nidetherd_response!(GetUtxosByCovenantIds);

    impl_into_nidetherd_notify_response!(NotifyBlockAdded);
    impl_into_nidetherd_notify_response!(NotifyNewBlockTemplate);
    impl_into_nidetherd_notify_response!(NotifyUtxosChanged);
    impl_into_nidetherd_notify_response!(NotifyPruningPointUtxoSetOverride);
    impl_into_nidetherd_notify_response!(NotifyFinalityConflict);
    impl_into_nidetherd_notify_response!(NotifyVirtualDaaScoreChanged);
    impl_into_nidetherd_notify_response!(NotifyVirtualChainChanged);
    impl_into_nidetherd_notify_response!(NotifySinkBlueScoreChanged);

    impl_into_nidetherd_notify_response!(NotifyUtxosChanged, StopNotifyingUtxosChanged);
    impl_into_nidetherd_notify_response!(NotifyPruningPointUtxoSetOverride, StopNotifyingPruningPointUtxoSetOverride);

    macro_rules! impl_into_nidetherd_response {
        ($name:tt) => {
            paste::paste! {
                impl_into_nidetherd_response_ex!(nidether_rpc_core::[<$name Response>],[<$name ResponseMessage>],[<$name Response>]);
            }
        };
        ($core_name:tt, $protowire_name:tt) => {
            paste::paste! {
                impl_into_nidetherd_response_base!(nidether_rpc_core::[<$core_name Response>],[<$protowire_name ResponseMessage>],[<$protowire_name Response>]);
            }
        };
    }
    use impl_into_nidetherd_response;

    macro_rules! impl_into_nidetherd_response_base {
        ($core_struct:path, $protowire_struct:ident, $variant:ident) => {
            // ----------------------------------------------------------------------------
            // rpc_core to protowire
            // ----------------------------------------------------------------------------

            impl From<RpcResult<$core_struct>> for $protowire_struct {
                fn from(item: RpcResult<$core_struct>) -> Self {
                    item.as_ref().map_err(|x| (*x).clone()).into()
                }
            }

            impl From<RpcError> for $protowire_struct {
                fn from(item: RpcError) -> Self {
                    let x: RpcResult<&$core_struct> = Err(item);
                    x.into()
                }
            }

            impl From<$protowire_struct> for nidetherd_response::Payload {
                fn from(item: $protowire_struct) -> Self {
                    nidetherd_response::Payload::$variant(item)
                }
            }

            impl From<$protowire_struct> for NidetherdResponse {
                fn from(item: $protowire_struct) -> Self {
                    Self { id: 0, payload: Some(nidetherd_response::Payload::$variant(item)) }
                }
            }
        };
    }
    use impl_into_nidetherd_response_base;

    macro_rules! impl_into_nidetherd_response_ex {
        ($core_struct:path, $protowire_struct:ident, $variant:ident) => {
            // ----------------------------------------------------------------------------
            // rpc_core to protowire
            // ----------------------------------------------------------------------------

            impl From<RpcResult<&$core_struct>> for nidetherd_response::Payload {
                fn from(item: RpcResult<&$core_struct>) -> Self {
                    nidetherd_response::Payload::$variant(item.into())
                }
            }

            impl From<RpcResult<&$core_struct>> for NidetherdResponse {
                fn from(item: RpcResult<&$core_struct>) -> Self {
                    Self { id: 0, payload: Some(item.into()) }
                }
            }

            impl From<RpcResult<$core_struct>> for nidetherd_response::Payload {
                fn from(item: RpcResult<$core_struct>) -> Self {
                    nidetherd_response::Payload::$variant(item.into())
                }
            }

            impl From<RpcResult<$core_struct>> for NidetherdResponse {
                fn from(item: RpcResult<$core_struct>) -> Self {
                    Self { id: 0, payload: Some(item.into()) }
                }
            }

            impl_into_nidetherd_response_base!($core_struct, $protowire_struct, $variant);

            // ----------------------------------------------------------------------------
            // protowire to rpc_core
            // ----------------------------------------------------------------------------

            impl TryFrom<&nidetherd_response::Payload> for $core_struct {
                type Error = RpcError;
                fn try_from(item: &nidetherd_response::Payload) -> RpcResult<Self> {
                    if let nidetherd_response::Payload::$variant(response) = item {
                        response.try_into()
                    } else {
                        Err(RpcError::MissingRpcFieldError("Payload".to_string(), stringify!($variant).to_string()))
                    }
                }
            }

            impl TryFrom<&NidetherdResponse> for $core_struct {
                type Error = RpcError;
                fn try_from(item: &NidetherdResponse) -> RpcResult<Self> {
                    item.payload
                        .as_ref()
                        .ok_or(RpcError::MissingRpcFieldError("NidetherResponse".to_string(), "Payload".to_string()))?
                        .try_into()
                }
            }
        };
    }
    use impl_into_nidetherd_response_ex;

    macro_rules! impl_into_nidetherd_notify_response {
        ($name:tt) => {
            impl_into_nidetherd_response!($name);

            paste::paste! {
                impl_into_nidetherd_notify_response_ex!(nidether_rpc_core::[<$name Response>],[<$name ResponseMessage>]);
            }
        };
        ($core_name:tt, $protowire_name:tt) => {
            impl_into_nidetherd_response!($core_name, $protowire_name);

            paste::paste! {
                impl_into_nidetherd_notify_response_ex!(nidether_rpc_core::[<$core_name Response>],[<$protowire_name ResponseMessage>]);
            }
        };
    }
    use impl_into_nidetherd_notify_response;

    macro_rules! impl_into_nidetherd_notify_response_ex {
        ($($core_struct:ident)::+, $protowire_struct:ident) => {
            // ----------------------------------------------------------------------------
            // rpc_core to protowire
            // ----------------------------------------------------------------------------

            impl<T> From<Result<(), T>> for $protowire_struct
            where
                T: Into<RpcError>,
            {
                fn from(item: Result<(), T>) -> Self {
                    item
                        .map(|_| $($core_struct)::+{})
                        .map_err(|err| err.into()).into()
                }
            }

        };
    }
    use impl_into_nidetherd_notify_response_ex;
}

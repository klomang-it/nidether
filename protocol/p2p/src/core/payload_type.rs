use crate::pb::nidetherd_message::Payload as NidetherdMessagePayload;

#[repr(u8)]
#[derive(Debug, Copy, Clone, Eq, Hash, PartialEq)]
pub enum NidetherdMessagePayloadType {
    Addresses = 0,
    Block,
    Transaction,
    BlockLocator,
    RequestAddresses,
    RequestRelayBlocks,
    RequestTransactions,
    IbdBlock,
    InvRelayBlock,
    InvTransactions,
    Ping,
    Pong,
    Verack,
    Version,
    TransactionNotFound,
    Reject,
    PruningPointUtxoSetChunk,
    RequestIbdBlocks,
    UnexpectedPruningPoint,
    IbdBlockLocator,
    IbdBlockLocatorHighestHash,
    RequestNextPruningPointUtxoSetChunk,
    DonePruningPointUtxoSetChunks,
    IbdBlockLocatorHighestHashNotFound,
    BlockWithTrustedData,
    DoneBlocksWithTrustedData,
    RequestPruningPointAndItsAnticone,
    BlockHeaders,
    RequestNextHeaders,
    DoneHeaders,
    RequestPruningPointUtxoSet,
    RequestHeaders,
    RequestBlockLocator,
    PruningPoints,
    RequestPruningPointProof,
    PruningPointProof,
    Ready,
    BlockWithTrustedDataV4,
    TrustedData,
    RequestIbdChainBlockLocator,
    IbdChainBlockLocator,
    RequestAntipast,
    RequestNextPruningPointAndItsAnticoneBlocks,
    BlockBody,
    RequestBlockBodies,
    RequestPruningPointSmtState,
    SmtMetadata,
    SmtLaneChunk,
    RequestNextPruningPointSmtChunk,
    PruningPointProofChunk,
    PruningPointProofChunksEnd,
    TrustedDataChunk,
    TrustedDataChunksEnd,
}

impl From<&NidetherdMessagePayload> for NidetherdMessagePayloadType {
    fn from(payload: &NidetherdMessagePayload) -> Self {
        match payload {
            NidetherdMessagePayload::Addresses(_) => NidetherdMessagePayloadType::Addresses,
            NidetherdMessagePayload::Block(_) => NidetherdMessagePayloadType::Block,
            NidetherdMessagePayload::Transaction(_) => NidetherdMessagePayloadType::Transaction,
            NidetherdMessagePayload::BlockLocator(_) => NidetherdMessagePayloadType::BlockLocator,
            NidetherdMessagePayload::RequestAddresses(_) => NidetherdMessagePayloadType::RequestAddresses,
            NidetherdMessagePayload::RequestRelayBlocks(_) => NidetherdMessagePayloadType::RequestRelayBlocks,
            NidetherdMessagePayload::RequestTransactions(_) => NidetherdMessagePayloadType::RequestTransactions,
            NidetherdMessagePayload::IbdBlock(_) => NidetherdMessagePayloadType::IbdBlock,
            NidetherdMessagePayload::InvRelayBlock(_) => NidetherdMessagePayloadType::InvRelayBlock,
            NidetherdMessagePayload::InvTransactions(_) => NidetherdMessagePayloadType::InvTransactions,
            NidetherdMessagePayload::Ping(_) => NidetherdMessagePayloadType::Ping,
            NidetherdMessagePayload::Pong(_) => NidetherdMessagePayloadType::Pong,
            NidetherdMessagePayload::Verack(_) => NidetherdMessagePayloadType::Verack,
            NidetherdMessagePayload::Version(_) => NidetherdMessagePayloadType::Version,
            NidetherdMessagePayload::TransactionNotFound(_) => NidetherdMessagePayloadType::TransactionNotFound,
            NidetherdMessagePayload::Reject(_) => NidetherdMessagePayloadType::Reject,
            NidetherdMessagePayload::PruningPointUtxoSetChunk(_) => NidetherdMessagePayloadType::PruningPointUtxoSetChunk,
            NidetherdMessagePayload::RequestIbdBlocks(_) => NidetherdMessagePayloadType::RequestIbdBlocks,
            NidetherdMessagePayload::UnexpectedPruningPoint(_) => NidetherdMessagePayloadType::UnexpectedPruningPoint,
            NidetherdMessagePayload::IbdBlockLocator(_) => NidetherdMessagePayloadType::IbdBlockLocator,
            NidetherdMessagePayload::IbdBlockLocatorHighestHash(_) => NidetherdMessagePayloadType::IbdBlockLocatorHighestHash,
            NidetherdMessagePayload::RequestNextPruningPointUtxoSetChunk(_) => {
                NidetherdMessagePayloadType::RequestNextPruningPointUtxoSetChunk
            }
            NidetherdMessagePayload::DonePruningPointUtxoSetChunks(_) => NidetherdMessagePayloadType::DonePruningPointUtxoSetChunks,
            NidetherdMessagePayload::IbdBlockLocatorHighestHashNotFound(_) => {
                NidetherdMessagePayloadType::IbdBlockLocatorHighestHashNotFound
            }
            NidetherdMessagePayload::BlockWithTrustedData(_) => NidetherdMessagePayloadType::BlockWithTrustedData,
            NidetherdMessagePayload::DoneBlocksWithTrustedData(_) => NidetherdMessagePayloadType::DoneBlocksWithTrustedData,
            NidetherdMessagePayload::RequestPruningPointAndItsAnticone(_) => {
                NidetherdMessagePayloadType::RequestPruningPointAndItsAnticone
            }
            NidetherdMessagePayload::BlockHeaders(_) => NidetherdMessagePayloadType::BlockHeaders,
            NidetherdMessagePayload::RequestNextHeaders(_) => NidetherdMessagePayloadType::RequestNextHeaders,
            NidetherdMessagePayload::DoneHeaders(_) => NidetherdMessagePayloadType::DoneHeaders,
            NidetherdMessagePayload::RequestPruningPointUtxoSet(_) => NidetherdMessagePayloadType::RequestPruningPointUtxoSet,
            NidetherdMessagePayload::RequestHeaders(_) => NidetherdMessagePayloadType::RequestHeaders,
            NidetherdMessagePayload::RequestBlockLocator(_) => NidetherdMessagePayloadType::RequestBlockLocator,
            NidetherdMessagePayload::PruningPoints(_) => NidetherdMessagePayloadType::PruningPoints,
            NidetherdMessagePayload::RequestPruningPointProof(_) => NidetherdMessagePayloadType::RequestPruningPointProof,
            NidetherdMessagePayload::PruningPointProof(_) => NidetherdMessagePayloadType::PruningPointProof,
            NidetherdMessagePayload::Ready(_) => NidetherdMessagePayloadType::Ready,
            NidetherdMessagePayload::BlockWithTrustedDataV4(_) => NidetherdMessagePayloadType::BlockWithTrustedDataV4,
            NidetherdMessagePayload::TrustedData(_) => NidetherdMessagePayloadType::TrustedData,
            NidetherdMessagePayload::RequestIbdChainBlockLocator(_) => NidetherdMessagePayloadType::RequestIbdChainBlockLocator,
            NidetherdMessagePayload::IbdChainBlockLocator(_) => NidetherdMessagePayloadType::IbdChainBlockLocator,
            NidetherdMessagePayload::RequestAntipast(_) => NidetherdMessagePayloadType::RequestAntipast,
            NidetherdMessagePayload::RequestNextPruningPointAndItsAnticoneBlocks(_) => {
                NidetherdMessagePayloadType::RequestNextPruningPointAndItsAnticoneBlocks
            }
            NidetherdMessagePayload::BlockBody(_) => NidetherdMessagePayloadType::BlockBody,
            NidetherdMessagePayload::RequestBlockBodies(_) => NidetherdMessagePayloadType::RequestBlockBodies,
            NidetherdMessagePayload::RequestPruningPointSmtState(_) => NidetherdMessagePayloadType::RequestPruningPointSmtState,
            NidetherdMessagePayload::SmtMetadata(_) => NidetherdMessagePayloadType::SmtMetadata,
            NidetherdMessagePayload::SmtLaneChunk(_) => NidetherdMessagePayloadType::SmtLaneChunk,
            NidetherdMessagePayload::RequestNextPruningPointSmtChunk(_) => {
                NidetherdMessagePayloadType::RequestNextPruningPointSmtChunk
            }
            NidetherdMessagePayload::PruningPointProofChunk(_) => NidetherdMessagePayloadType::PruningPointProofChunk,
            NidetherdMessagePayload::PruningPointProofChunksEnd(_) => NidetherdMessagePayloadType::PruningPointProofChunksEnd,
            NidetherdMessagePayload::TrustedDataChunk(_) => NidetherdMessagePayloadType::TrustedDataChunk,
            NidetherdMessagePayload::TrustedDataChunksEnd(_) => NidetherdMessagePayloadType::TrustedDataChunksEnd,
        }
    }
}

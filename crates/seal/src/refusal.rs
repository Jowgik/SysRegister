//! Every refusal the seal gives: one variant and one code per cause (JG700 to JG799), and the abstract unit's refusal
//! passed up as it is, with its own code. A refusal is a value, never a panic and never a string
//! (founder-rulings.md#the-test, founder-rulings.md#no-sql-and-strict-code).

use base::refusal::Refusal as UnitRefusal;
use base::words::Said;

/// Why the seal refused.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refusal {
    /// The abstract unit refused: an id, a leaf or a hash field.
    Unit(UnitRefusal),
    /// A sequence number is below 1.
    SequenceNotPositive,
    /// The next sequence number does not fit 63 bits.
    SequenceExhausted,
    /// A count is below 1.
    CountNotPositive,
    /// A count or a length does not fit 63 bits.
    CountBeyondRange,
    /// A table is given with no leaves: an empty table is absent from a block, never a stand-in root.
    TableWithoutLeaves,
    /// A commit, or a stored block, names the same table twice.
    TableRepeated,
    /// A stored block holds no table.
    BlockWithoutEntries,
    /// A publication, a chain or a head names another wall than the one asked about.
    OfAnotherWall,
    /// Two observed commits carry the same number, or one unsealed transaction is given twice.
    ObservedCommitRepeated,
    /// A proof's index is not below its size.
    ProofIndexOutOfRange,
    /// A proof's path is shorter or longer than its tree needs.
    ProofPathLength,
    /// A proof's path does not lead from the leaf to the root.
    ProofDoesNotReachRoot,
    /// A proof's size is not the leaf count its block holds for the table.
    ProofSizeNotTheBlocks,
    /// A block holds no root for the table the proof names.
    ProofTableNotInBlock,
    /// The transaction a commit is sealed for is not stored in the database transaction that seals it.
    CommitTransactionNotStored,
    /// A stored block holds a count for a table and no root, or a root and no count.
    EntryNotWhole,
    /// The publication target refused the write.
    PublishRefused,
    /// The publication target already holds another head for that wall and number.
    PublishConflict,
    /// The publication target could not be reached: no answer came back.
    PublishUnreachable,
    /// The publication target answered the request with a failure: the HTTP status, the error code and the message it answered with.
    PublishAnswered(Answered),
    /// The publication target answered and the body of its answer could not be read whole.
    PublishBodyUnreadable,
    /// The certificates the publication target is trusted by do not build into a trust store.
    TrustStoreNotBuilt,
    /// The publication target answered and holds no head at the number written, though that number is at or below its
    /// latest, or another write for that number has not landed: the write cannot be settled against what it holds.
    PublishUnsettled,
    /// The publication target lists a wall's latest number and holds no head there: only a delete marker is left of its key.
    PublishHeadGone,
    /// A batch of changed units names a unit twice.
    UnitRepeatedInBatch,
    /// The wall's tree holds no hash for the unit asked about.
    UnitNotInWall,
    /// A signature is not 64 bytes.
    SignatureNotSixtyFourBytes,
    /// The sealer's public key is not 32 bytes of a valid key.
    SealerKeyNotValid,
    /// A signed head's signature is not the sealer's over its wall, number and head.
    HeadSignatureRefused,
    /// A stored block names both a transaction and a repeat, or neither: a block seals one of them.
    BlockSealsNotOne,
    /// A key the head store lists under a wall's prefix holds no head number.
    HeadKeyUnreadable,
    /// A stored previous-head case number names no case: a block is its wall's first or follows a head.
    PreviousUnknown,
    /// The head store lists a version of a head's key with no version id, or an entry of a wall's heads with no key: it is present
    /// and cannot be read by its name.
    PublishVersionUnnamed,
    /// The head store answered a read of a head at one number with the head of another number.
    HeadOfAnotherNumber,
    /// The head store holds no head at the number of a block that was read, so no sealer's signature of the block stands yet.
    HeadNotWritten,
    /// No block of the wall seals the transaction asked about.
    TransactionNotSealed,
    /// A block number asked of an intact chain is not one the chain holds.
    BlockNotInChain,
    /// The block that sealed a leaf is numbered above the head it is to be held under: a head holds the blocks at or below it.
    SealedAfterHead,
    /// The head store holds another sealer public key under a wall's key name than the one a write is signed by: a wall's key is
    /// written once and never replaced.
    SealerKeyConflict,
}

base::coded! {
    Refusal passes [Unit = 1]
    carries [PublishAnswered = base::Code::PublishAnswered]
    SequenceNotPositive = base::Code::SequenceNotPositive,
    SequenceExhausted = base::Code::SequenceExhausted,
    CountNotPositive = base::Code::CountNotPositive,
    CountBeyondRange = base::Code::CountBeyondRange,
    TableWithoutLeaves = base::Code::TableWithoutLeaves,
    TableRepeated = base::Code::TableRepeated,
    BlockWithoutEntries = base::Code::BlockWithoutEntries,
    OfAnotherWall = base::Code::OfAnotherWall,
    ObservedCommitRepeated = base::Code::ObservedCommitRepeated,
    ProofIndexOutOfRange = base::Code::ProofIndexOutOfRange,
    ProofPathLength = base::Code::ProofPathLength,
    ProofDoesNotReachRoot = base::Code::ProofDoesNotReachRoot,
    ProofSizeNotTheBlocks = base::Code::ProofSizeNotTheBlocks,
    ProofTableNotInBlock = base::Code::ProofTableNotInBlock,
    CommitTransactionNotStored = base::Code::CommitTransactionNotStored,
    EntryNotWhole = base::Code::EntryNotWhole,
    PublishRefused = base::Code::PublishRefused,
    PublishConflict = base::Code::PublishConflict,
    PublishUnreachable = base::Code::PublishUnreachable,
    PublishUnsettled = base::Code::PublishUnsettled,
    PublishHeadGone = base::Code::PublishHeadGone,
    UnitRepeatedInBatch = base::Code::UnitRepeatedInBatch,
    UnitNotInWall = base::Code::UnitNotInWall,
    SignatureNotSixtyFourBytes = base::Code::SignatureNotSixtyFourBytes,
    SealerKeyNotValid = base::Code::SealerKeyNotValid,
    HeadSignatureRefused = base::Code::HeadSignatureRefused,
    BlockSealsNotOne = base::Code::BlockSealsNotOne,
    PublishBodyUnreadable = base::Code::PublishBodyUnreadable,
    TrustStoreNotBuilt = base::Code::TrustStoreNotBuilt,
    HeadKeyUnreadable = base::Code::HeadKeyUnreadable,
    PreviousUnknown = base::Code::PreviousUnknown,
    PublishVersionUnnamed = base::Code::PublishVersionUnnamed,
    HeadOfAnotherNumber = base::Code::HeadOfAnotherNumber,
    HeadNotWritten = base::Code::HeadNotWritten,
    TransactionNotSealed = base::Code::TransactionNotSealed,
    BlockNotInChain = base::Code::BlockNotInChain,
    SealedAfterHead = base::Code::SealedAfterHead,
    SealerKeyConflict = base::Code::SealerKeyConflict,
}

impl Refusal {
    /// What the refusal says and the next step: the abstract unit's words for a refusal it passes up; the seal writes none for its own
    /// codes.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::Unit(passed) => passed.words(),
            Self::SequenceNotPositive
            | Self::SequenceExhausted
            | Self::CountNotPositive
            | Self::CountBeyondRange
            | Self::TableWithoutLeaves
            | Self::TableRepeated
            | Self::BlockWithoutEntries
            | Self::OfAnotherWall
            | Self::ObservedCommitRepeated
            | Self::ProofIndexOutOfRange
            | Self::ProofPathLength
            | Self::ProofDoesNotReachRoot
            | Self::ProofSizeNotTheBlocks
            | Self::ProofTableNotInBlock
            | Self::CommitTransactionNotStored
            | Self::EntryNotWhole
            | Self::PublishRefused
            | Self::PublishConflict
            | Self::PublishUnreachable
            | Self::PublishAnswered(_)
            | Self::PublishBodyUnreadable
            | Self::TrustStoreNotBuilt
            | Self::PublishUnsettled
            | Self::PublishHeadGone
            | Self::UnitRepeatedInBatch
            | Self::UnitNotInWall
            | Self::SignatureNotSixtyFourBytes
            | Self::SealerKeyNotValid
            | Self::HeadSignatureRefused
            | Self::BlockSealsNotOne
            | Self::HeadKeyUnreadable
            | Self::PreviousUnknown
            | Self::PublishVersionUnnamed
            | Self::HeadOfAnotherNumber
            | Self::HeadNotWritten
            | Self::TransactionNotSealed
            | Self::BlockNotInChain
            | Self::SealedAfterHead
            | Self::SealerKeyConflict => Said::Unsaid,
        }
    }
}

/// How the publication target answered a request it failed: its HTTP status, and the error code and the message its answer
/// named. A code or a message is absent when the answer named none (a failed HEAD request has no body), never a stand-in text.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Answered {
    status: u16,
    code: Option<String>,
    message: Option<String>,
}

impl Answered {
    /// The answer of status `status`, naming the error code `code` and the message `message` when it named them.
    #[must_use]
    pub const fn new(status: u16, code: Option<String>, message: Option<String>) -> Self {
        Self { status, code, message }
    }

    /// The HTTP status the target answered with.
    #[must_use]
    pub const fn status(&self) -> u16 {
        self.status
    }

    /// The error code the answer named, when it named one.
    #[must_use]
    pub fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }

    /// The message the answer named, when it named one.
    #[must_use]
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }
}

impl From<UnitRefusal> for Refusal {
    fn from(passed: UnitRefusal) -> Self {
        Self::Unit(passed)
    }
}

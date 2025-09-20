//! Shared Interfaces for Luckee DAO
//! 
//! 定义Luckee DAO生态系统中的共享接口和数据结构

use cosmwasm_schema::cw_serde;
use cosmwasm_std::{Binary, Timestamp, Uint128, Addr, StdError};
use cw_storage_plus::{PrimaryKey, KeyDeserialize, Key};

// ==================== 通用数据结构 ====================

#[cw_serde]
/// 时间控制模式
pub enum TimeControlMode {
    BlockHeight {
        commitment_height: u64,
        reveal_height: u64,
    },
    TimeInterval {
        commitment_duration: u64,
        reveal_duration: u64,
    },
}

#[cw_serde]
/// 投票奖励信息
pub struct VotingReward {
    pub name: String,
    pub description: String,
    pub image_uri: Option<String>,
    pub external_link: Option<String>,
    pub attributes: Option<Vec<RewardAttribute>>,
    pub background_color: Option<String>,
    pub animation_url: Option<String>,
    pub youtube_url: Option<String>,
}

#[cw_serde]
/// 奖励属性
pub struct RewardAttribute {
    pub trait_type: String,
    pub value: String,
    pub display_type: Option<String>,
}

#[cw_serde]
/// 抽奖会话状态
pub enum LotteryStatus {
    Created,
    CommitmentPhase,
    RevealPhase,
    Completed,
    Cancelled,
}

#[cw_serde]
/// 算法类型
pub enum AlgorithmType {
    SingleTargetLottery,
    MultiTargetVoting,
    MultiLevelVoting,
}

impl AlgorithmType {
    pub fn as_str(&self) -> &'static str {
        match self {
            AlgorithmType::SingleTargetLottery => "single_target_lottery",
            AlgorithmType::MultiTargetVoting => "multi_target_voting",
            AlgorithmType::MultiLevelVoting => "multi_level_voting",
        }
    }
}

impl<'a> PrimaryKey<'a> for AlgorithmType {
    type Prefix = ();
    type SubPrefix = ();
    type Suffix = Self;
    type SuperSuffix = Self;

    fn key(&self) -> Vec<Key<'_>> {
        vec![Key::Ref(self.as_str().as_bytes())]
    }
}

impl KeyDeserialize for AlgorithmType {
    type Output = Self;

    fn from_vec(value: Vec<u8>) -> Result<Self, StdError> {
        let s = String::from_utf8(value).map_err(|_| StdError::parse_err("AlgorithmType", "invalid utf8"))?;
        match s.as_str() {
            "single_target_lottery" => Ok(AlgorithmType::SingleTargetLottery),
            "multi_target_voting" => Ok(AlgorithmType::MultiTargetVoting),
            "multi_level_voting" => Ok(AlgorithmType::MultiLevelVoting),
            _ => Err(StdError::parse_err("AlgorithmType", "unknown variant")),
        }
    }
}

// ==================== NFT合约接口 ====================

#[cw_serde]
/// NFT合约实例化消息
pub struct NftInstantiateMsg {
    pub name: String,
    pub symbol: String,
    pub minter: String,
    pub participants: Vec<String>,
    pub max_participants: u32,
    pub session_active: Option<bool>,
}

#[cw_serde]
/// NFT合约执行消息
pub enum NftExecuteMsg {
    // 投票相关
    SubmitCommitment { 
        commitment_hash: String, 
        salt: String 
    },
    SubmitReveal { 
        vote_data: Binary, 
        salt: String 
    },
    
    // 参与者管理（仅管理员）
    AddParticipant { 
        participant: String 
    },
    AddParticipants { 
        participants: Vec<String> 
    },
    RemoveParticipant { 
        participant: String 
    },
    
    // NFT转移控制（仅管理员）
    SetTransfersLocked { 
        locked: bool 
    },
    SetSessionActive { 
        active: bool 
    },
    
    // NFT转移（公开）
    TransferNft { 
        recipient: String, 
        token_id: String 
    },
}

#[cw_serde]
/// NFT合约查询消息
pub enum NftQueryMsg {
    // 参与者相关
    GetParticipants {},
    IsParticipant { participant: String },
    GetParticipantCount {},
    GetMaxParticipants {},
    GetParticipantIndex { address: String },
    
    // 投票数据相关
    GetCommitment { participant: String },
    GetReveal { participant: String },
    GetAllCommitments {},
    GetAllReveals {},
    HasCommitment { participant: String },
    HasReveal { participant: String },
    
    // 会话状态
    GetSessionActive {},
    GetTransfersLocked {},
    GetSessionMeta {},
    
    // NFT相关
    OwnerOf { token_id: String },
    
    // 时间相关
    GetCurrentTime {},
    GetCurrentHeight {},
    
    // 批量查询
    CanAddParticipants { count: u32 },
    GetVotingStatus {},
}

#[cw_serde]
/// 会话元数据
pub struct NftSessionMeta {
    pub participants: Vec<String>,
    pub max_participants: u32,
    pub session_active: bool,
}

#[cw_serde]
/// 承诺信息
pub struct CommitmentInfo {
    pub participant: String,
    pub commitment_hash: String,
    pub salt: String,
    pub submitted_at: u64,
}

#[cw_serde]
/// 揭示信息
pub struct RevealInfo {
    pub participant: String,
    pub vote_data: Binary,
    pub salt: String,
    pub submitted_at: u64,
}

#[cw_serde]
/// 投票状态
pub struct VotingStatus {
    pub total_participants: u32,
    pub commitments_count: u32,
    pub reveals_count: u32,
    pub session_active: bool,
    pub all_committed: bool,
    pub all_revealed: bool,
}

// ==================== 主控合约接口 ====================

#[cw_serde]
/// 主控合约实例化消息
pub struct MainInstantiateMsg {
    pub admin: String,
    pub min_participants: u32,
    pub max_participants: u32,
    pub default_time_control: TimeControlMode,
    pub fee_amount: Option<Uint128>,
    pub reward_nft_contract: Option<String>,
}

#[cw_serde]
/// 主控合约执行消息
pub enum MainExecuteMsg {
    // 会话管理
    CreateLotteryFromNft {
        title: String,
        description: String,
        nft_contract: String,
        time_control: Option<TimeControlMode>,
        reward: VotingReward,
    },
    ExecuteLottery {
        session_id: String,
        random_seed: Option<u64>,
    },
    CancelLottery {
        session_id: String,
    },
    
    // 奖品管理
    CreateRewardNft {
        session_id: String,
    },
    
    // 配置管理（仅管理员）
    UpdateConfig {
        min_participants: Option<u32>,
        max_participants: Option<u32>,
        default_time_control: Option<TimeControlMode>,
        fee_amount: Option<Uint128>,
    },
    PauseContract {},
    ResumeContract {},
}

#[cw_serde]
/// 主控合约查询消息
pub enum MainQueryMsg {
    GetLotterySession { session_id: String },
    GetLotteryResult { session_id: String },
    ListSessions { 
        start_after: Option<String>, 
        limit: Option<u32>,
        status: Option<LotteryStatus>,
    },
    GetContractStats {},
    GetConfig {},
    GetParticipants { session_id: String },
    IsCommitmentPhaseEnded { session_id: String },
    IsRevealPhaseEnded { session_id: String },
    GetCurrentTime {},
    GetCurrentHeight {},
    
    // 从NFT合约查询投票数据
    GetNftParticipants { nft_contract: String },
    IsNftParticipant { nft_contract: String, participant: String },
    GetNftVotingStatus { nft_contract: String },
}

#[cw_serde]
/// 抽奖会话
pub struct LotterySession {
    pub session_id: String,
    pub title: String,
    pub description: String,
    pub participants: Vec<String>,
    pub nft_contract: Option<String>,
    pub creator: String,
    pub status: LotteryStatus,
    pub created_at: Timestamp,
    pub created_height: u64,
    pub time_control: TimeControlMode,
    pub commitment_deadline: Option<Timestamp>,
    pub reveal_deadline: Option<Timestamp>,
    pub commitment_deadline_height: Option<u64>,
    pub reveal_deadline_height: Option<u64>,
    pub reward: VotingReward,
    pub result: Option<LotteryResult>,
}

#[cw_serde]
/// 抽奖结果
pub struct LotteryResult {
    pub session_id: String,
    pub winner: String,
    pub random_seed: u64,
    pub random_number: u64,
    pub result_hash: String,
    pub total_participants: u32,
    pub executed_at: Timestamp,
    pub algorithm_type: String,
}

#[cw_serde]
/// 合约配置
pub struct Config {
    pub admin: Addr,
    pub min_participants: u32,
    pub max_participants: u32,
    pub default_time_control: TimeControlMode,
    pub fee_amount: Option<Uint128>,
    pub paused: bool,
    pub reward_nft_contract: Option<String>,
}

#[cw_serde]
/// 合约统计
pub struct ContractStats {
    pub total_sessions: u64,
    pub active_sessions: u64,
    pub completed_sessions: u64,
    pub cancelled_sessions: u64,
    pub total_participants: u64,
}

// ==================== 奖品NFT合约接口 ====================

#[cw_serde]
/// 奖品NFT元数据
pub struct RewardNftMetadata {
    pub name: String,
    pub description: String,
    pub image_uri: Option<String>,
    pub external_link: Option<String>,
    pub attributes: Option<Vec<RewardNftAttribute>>,
    pub background_color: Option<String>,
    pub animation_url: Option<String>,
    pub youtube_url: Option<String>,
    pub minted_at: Timestamp,
    pub lottery_session_id: String,
    pub winner: String,
}

#[cw_serde]
/// 奖品NFT属性
pub struct RewardNftAttribute {
    pub trait_type: String,
    pub value: String,
    pub display_type: Option<String>,
}

#[cw_serde]
/// 奖品NFT执行消息
pub enum RewardExecuteMsg {
    MintReward {
        token_id: String,
        winner: String,
        lottery_session_id: String,
        metadata: RewardNftMetadata,
    },
}

// ==================== 算法相关 ====================

#[cw_serde]
/// 单目标算法参数
pub struct SingleTargetParams {
    pub participants: Vec<String>,
    pub random_seed: Option<u64>,
    pub weights: Option<Vec<u32>>,
}

#[cw_serde]
/// 单目标算法结果
pub struct SingleTargetResult {
    pub winner: String,
    pub random_seed: u64,
    pub result_hash: String,
    pub random_number: u64,
    pub total_participants: u32,
}

// ==================== 错误类型 ====================

#[cw_serde]
/// 合约错误类型
pub enum ContractError {
    Unauthorized,
    SessionNotFound,
    ParticipantNotFound,
    InvalidState,
    TimeNotReached,
    AlreadyVoted,
    InvalidCommitment,
    InsufficientParticipants,
    TooManyParticipants,
    ContractPaused,
    InvalidAddress,
    DuplicateParticipant,
    CannotRemoveVotedParticipant,
    MaximumParticipantsReached,
    RewardNftNotConfigured,
    OnlyAdminCanExecute,
    OnlyCreatorCanCancel,
    CannotCancelCompletedLottery,
    CannotCreateRewardAfterCompletion,
    NotAllParticipantsRevealed,
    InvalidCommitmentVerification,
    MustSubmitCommitmentFirst,
    CommitmentAlreadySubmitted,
    RevealAlreadySubmitted,
    SessionNotActive,
    TransfersLocked,
    OnlyAdminCanSetLock,
    OnlyAdminCanSetSessionActive,
    OnlyAdminCanAddParticipants,
    OnlyAdminCanRemoveParticipants,
    OnlyAdminCanUpdateConfig,
    OnlyAdminCanPauseContract,
    OnlyAdminCanResumeContract,
    OnlyAdminCanCreateRewardNft,
    Generic(String),
}

impl From<ContractError> for cosmwasm_std::StdError {
    fn from(err: ContractError) -> Self {
        match err {
            ContractError::Unauthorized => StdError::generic_err("Unauthorized"),
            ContractError::SessionNotFound => StdError::not_found("Session not found"),
            ContractError::ParticipantNotFound => StdError::not_found("Participant not found"),
            ContractError::InvalidState => StdError::generic_err("Invalid state"),
            ContractError::TimeNotReached => StdError::generic_err("Time not reached"),
            ContractError::AlreadyVoted => StdError::generic_err("Already voted"),
            ContractError::InvalidCommitment => StdError::generic_err("Invalid commitment"),
            ContractError::InsufficientParticipants => StdError::generic_err("Insufficient participants"),
            ContractError::TooManyParticipants => StdError::generic_err("Too many participants"),
            ContractError::ContractPaused => StdError::generic_err("Contract is paused"),
            ContractError::InvalidAddress => StdError::generic_err("Invalid address"),
            ContractError::DuplicateParticipant => StdError::generic_err("Duplicate participant"),
            ContractError::CannotRemoveVotedParticipant => StdError::generic_err("Cannot remove voted participant"),
            ContractError::MaximumParticipantsReached => StdError::generic_err("Maximum participants reached"),
            ContractError::RewardNftNotConfigured => StdError::generic_err("Reward NFT not configured"),
            ContractError::OnlyAdminCanExecute => StdError::generic_err("Only admin can execute"),
            ContractError::OnlyCreatorCanCancel => StdError::generic_err("Only creator can cancel"),
            ContractError::CannotCancelCompletedLottery => StdError::generic_err("Cannot cancel completed lottery"),
            ContractError::CannotCreateRewardAfterCompletion => StdError::generic_err("Cannot create reward after completion"),
            ContractError::NotAllParticipantsRevealed => StdError::generic_err("Not all participants revealed"),
            ContractError::InvalidCommitmentVerification => StdError::generic_err("Invalid commitment verification"),
            ContractError::MustSubmitCommitmentFirst => StdError::generic_err("Must submit commitment first"),
            ContractError::CommitmentAlreadySubmitted => StdError::generic_err("Commitment already submitted"),
            ContractError::RevealAlreadySubmitted => StdError::generic_err("Reveal already submitted"),
            ContractError::SessionNotActive => StdError::generic_err("Session not active"),
            ContractError::TransfersLocked => StdError::generic_err("Transfers locked"),
            ContractError::OnlyAdminCanSetLock => StdError::generic_err("Only admin can set lock"),
            ContractError::OnlyAdminCanSetSessionActive => StdError::generic_err("Only admin can set session active"),
            ContractError::OnlyAdminCanAddParticipants => StdError::generic_err("Only admin can add participants"),
            ContractError::OnlyAdminCanRemoveParticipants => StdError::generic_err("Only admin can remove participants"),
            ContractError::OnlyAdminCanUpdateConfig => StdError::generic_err("Only admin can update config"),
            ContractError::OnlyAdminCanPauseContract => StdError::generic_err("Only admin can pause contract"),
            ContractError::OnlyAdminCanResumeContract => StdError::generic_err("Only admin can resume contract"),
            ContractError::OnlyAdminCanCreateRewardNft => StdError::generic_err("Only admin can create reward NFT"),
            ContractError::Generic(msg) => StdError::generic_err(msg),
        }
    }
}

// ==================== 工具函数 ====================

/// 验证承诺哈希
pub fn verify_commitment(commitment_hash: &str, vote_data: &[u8], salt: &str) -> bool {
    use sha2::{Sha256, Digest};
    let mut hasher = Sha256::new();
    hasher.update(vote_data);
    hasher.update(salt.as_bytes());
    let calculated_hash = format!("{:x}", hasher.finalize());
    calculated_hash == commitment_hash
}

/// 生成承诺哈希
pub fn generate_commitment_hash(vote_data: &[u8], salt: &str) -> String {
    use sha2::{Sha256, Digest};
    let mut hasher = Sha256::new();
    hasher.update(vote_data);
    hasher.update(salt.as_bytes());
    format!("{:x}", hasher.finalize())
}

/// 生成随机种子
pub fn generate_random_seed(block_hash: &str, timestamp: u64) -> u64 {
    use sha2::{Sha256, Digest};
    let mut hasher = Sha256::new();
    hasher.update(block_hash.as_bytes());
    hasher.update(timestamp.to_be_bytes());
    let hash = hasher.finalize();
    
    let mut seed_bytes = [0u8; 8];
    seed_bytes.copy_from_slice(&hash[0..8]);
    u64::from_be_bytes(seed_bytes)
}

/// 验证参与者地址唯一性
pub fn validate_unique_participants(participants: &[String]) -> Result<(), ContractError> {
    let mut unique_participants = std::collections::HashSet::new();
    for participant in participants {
        if !unique_participants.insert(participant) {
            return Err(ContractError::DuplicateParticipant);
        }
    }
    Ok(())
}

/// 验证参与者数量
pub fn validate_participant_count(
    participants: &[String],
    min_participants: u32,
    max_participants: u32,
) -> Result<(), ContractError> {
    let count = participants.len() as u32;
    
    if count < min_participants {
        return Err(ContractError::InsufficientParticipants);
    }
    
    if count > max_participants {
        return Err(ContractError::TooManyParticipants);
    }
    
    Ok(())
}

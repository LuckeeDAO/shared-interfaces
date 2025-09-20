# Shared Interfaces

Luckee DAO 生态系统中的共享接口定义库。

## 功能特性

- **统一接口**：定义所有合约间的标准接口
- **类型安全**：提供类型安全的数据结构
- **工具函数**：提供通用的工具函数
- **错误处理**：统一的错误类型定义

## 包含的接口

### 1. 通用数据结构
- `TimeControlMode` - 时间控制模式
- `VotingReward` - 投票奖励信息
- `LotteryStatus` - 抽奖会话状态
- `AlgorithmType` - 算法类型

### 2. NFT合约接口
- `NftInstantiateMsg` - 实例化消息
- `NftExecuteMsg` - 执行消息
- `NftQueryMsg` - 查询消息
- `NftSessionMeta` - 会话元数据
- `CommitmentInfo` - 承诺信息
- `RevealInfo` - 揭示信息
- `VotingStatus` - 投票状态

### 3. 主控合约接口
- `MainInstantiateMsg` - 实例化消息
- `MainExecuteMsg` - 执行消息
- `MainQueryMsg` - 查询消息
- `LotterySession` - 抽奖会话
- `LotteryResult` - 抽奖结果
- `Config` - 合约配置
- `ContractStats` - 合约统计

### 4. 奖品NFT合约接口
- `RewardNftMetadata` - 奖品NFT元数据
- `RewardExecuteMsg` - 执行消息

### 5. 算法相关
- `SingleTargetParams` - 单目标算法参数
- `SingleTargetResult` - 单目标算法结果

### 6. 错误处理
- `ContractError` - 统一的错误类型
- 错误转换和映射

### 7. 工具函数
- `verify_commitment` - 验证承诺哈希
- `generate_commitment_hash` - 生成承诺哈希
- `generate_random_seed` - 生成随机种子
- `validate_unique_participants` - 验证参与者唯一性
- `validate_participant_count` - 验证参与者数量

## 使用方法

### 在Cargo.toml中添加依赖

```toml
[dependencies]
shared-interfaces = { git = "https://github.com/luckee-dao/shared-interfaces.git", branch = "main" }
```

### 在代码中使用

```rust
use shared_interfaces::{
    NftExecuteMsg, NftQueryMsg, VotingStatus,
    MainExecuteMsg, MainQueryMsg, LotterySession,
    verify_commitment, ContractError
};

// 使用NFT合约接口
let commitment_msg = NftExecuteMsg::SubmitCommitment {
    commitment_hash: "hash".to_string(),
    salt: "salt".to_string(),
};

// 使用主控合约接口
let lottery_msg = MainExecuteMsg::CreateLotteryFromNft {
    title: "Test Lottery".to_string(),
    description: "A test lottery".to_string(),
    nft_contract: "nft_contract".to_string(),
    time_control: None,
    reward: VotingReward {
        name: "Test Reward".to_string(),
        description: "Test reward description".to_string(),
        image_uri: None,
        external_link: None,
        attributes: None,
        background_color: None,
        animation_url: None,
        youtube_url: None,
    },
};

// 使用工具函数
let is_valid = verify_commitment("hash", b"vote_data", "salt");
```

## 开发

### 构建

```bash
cargo build
```

### 测试

```bash
cargo test
```

### 文档生成

```bash
cargo doc --open
```

## 版本管理

本库使用语义化版本控制：

- **主版本号**：不兼容的API修改
- **次版本号**：向下兼容的功能性新增
- **修订号**：向下兼容的问题修正

## 贡献

欢迎贡献代码！请查看 [CONTRIBUTING.md](CONTRIBUTING.md) 了解详情。

## 许可证

MIT License

## 支持

- 文档：https://docs.luckee-dao.com
- 问题：https://github.com/luckee-dao/shared-interfaces/issues
- 讨论：https://github.com/luckee-dao/shared-interfaces/discussions

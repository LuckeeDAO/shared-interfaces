# CI 配置说明

## 🔧 GitHub Actions 工作流配置

### 工作流概述

这个仓库包含一个完整的 CI/CD 工作流，包括：

1. **测试阶段** (`test`): 代码格式化检查、Clippy 检查、单元测试、构建和文档生成
2. **安全审计** (`security`): 使用 `cargo audit` 进行安全漏洞检查
3. **发布阶段** (`publish`): 自动发布到 crates.io

### 配置要求

#### 1. 仓库 Secrets 配置

为了启用自动发布功能，需要在 GitHub 仓库设置中配置以下 secret：

```bash
# 在 GitHub 仓库设置 > Secrets and variables > Actions 中添加：
CARGO_REGISTRY_TOKEN=your_crates_io_token_here
```

#### 2. 获取 Crates.io Token

1. 访问 [crates.io](https://crates.io)
2. 登录您的账户
3. 进入 [Account Settings](https://crates.io/me)
4. 在 "API Tokens" 部分创建新的 token
5. 复制 token 并添加到 GitHub Secrets

#### 3. 环境保护规则（可选）

为了增强安全性，可以配置环境保护规则：

1. 在仓库设置中创建 `production` 环境
2. 配置环境保护规则（如需要审核者批准）
3. 将 `CARGO_REGISTRY_TOKEN` 配置为环境级别的 secret

### 工作流触发条件

- **测试和安全审计**: 每次 push 到 `main` 或 `develop` 分支，以及所有 Pull Request
- **发布**: 仅当 push 到 `main` 分支时触发

### 故障排除

#### 常见问题

1. **CARGO_REGISTRY_TOKEN 未设置**
   ```
   Error: CARGO_REGISTRY_TOKEN is not set
   ```
   **解决方案**: 确保在仓库 Secrets 中正确配置了 `CARGO_REGISTRY_TOKEN`

2. **发布权限不足**
   ```
   error: failed to publish: api errors (status 403 Forbidden)
   ```
   **解决方案**: 确保 token 有发布权限，并且包名在 crates.io 上可用

3. **版本冲突**
   ```
   error: failed to publish: api errors (status 400 Bad Request)
   ```
   **解决方案**: 检查 `Cargo.toml` 中的版本号，确保版本号已递增

### 最佳实践

1. **版本管理**: 使用语义化版本控制 (SemVer)
2. **测试覆盖**: 确保所有代码都有适当的测试覆盖
3. **文档**: 保持文档的完整性和准确性
4. **安全**: 定期运行安全审计，及时修复漏洞

### 本地测试

在推送之前，可以在本地运行相同的检查：

```bash
# 格式化检查
cargo fmt -- --check

# Clippy 检查
cargo clippy --all-targets --all-features -- -D warnings

# 运行测试
cargo test --verbose

# 构建
cargo build --release

# 生成文档
cargo doc --no-deps

# 安全审计
cargo audit
```

### 工作流文件位置

- 主工作流文件: `.github/workflows/ci.yml`
- 配置说明: `.github/CI_SETUP.md` (本文件)

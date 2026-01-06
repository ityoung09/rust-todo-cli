# Todo CLI

一个使用 Rust 编写的命令行待办任务管理工具。

## ✨ 功能特性

- **创建待办** - 通过命令行参数或交互式输入创建新的待办任务
- **查询待办** - 支持按标题和内容筛选查询待办任务
- **持久化存储** - 数据以 JSON 格式保存到本地文件

## 🚀 快速开始

### 环境要求

- Rust 2024 Edition
- Cargo 包管理器

### 安装

```bash
# 克隆项目
git clone <repository-url>
cd rust-study-251225

# 编译项目
cargo build --release
```

### 使用方法

#### 创建待办任务

```bash
# 交互式创建（会提示输入标题和内容）
cargo run -- create

# 直接指定标题和内容
cargo run -- create -t "学习 Rust" -c "阅读 Rust 官方文档"
```

#### 查询待办任务

```bash
# 查询所有待办
cargo run -- list

# 按标题筛选
cargo run -- list -t "学习"

# 按内容筛选
cargo run -- list -c "文档"

# 同时按标题和内容筛选
cargo run -- list -t "学习" -c "文档"
```

## 📁 项目结构

```
rust-study-251225/
├── Cargo.toml          # 项目配置和依赖
├── src/
│   ├── main.rs         # 程序入口
│   ├── todo.rs         # todo 模块声明
│   └── todo/
│       ├── core.rs     # 核心数据结构（TodoItem, TodoCommand 等）
│       ├── create.rs   # 创建待办功能
│       ├── list.rs     # 列表查询功能
│       └── storage.rs  # 数据持久化
└── todo.json           # 数据存储文件
```

## 🔧 依赖

| 依赖库 | 版本 | 用途 |
|--------|------|------|
| clap | 4.5.54 | 命令行参数解析 |
| serde | 1.0.228 | 序列化/反序列化 |
| serde_json | 1.0.148 | JSON 处理 |

## 📋 待完成功能 (TODO)

以下是一些可以进一步完善的功能：

### 核心功能

- [ ] **删除待办** - 添加 `delete` 命令，支持按 ID 或标题删除待办
- [ ] **更新待办** - 添加 `update` 命令，修改已有待办的标题或内容
- [ ] **完成状态** - 为待办添加完成/未完成状态标记
- [ ] **待办 ID** - 为每个待办分配唯一 ID，便于操作和管理

### 用户体验

- [ ] **彩色输出** - 使用 `colored` 或 `termcolor` 库美化终端输出
- [ ] **表格展示** - 使用 `prettytable-rs` 或 `comfy-table` 以表格形式展示待办
- [ ] **优先级** - 支持设置待办优先级（高/中/低）
- [ ] **截止日期** - 支持设置和展示待办截止时间
- [ ] **创建时间** - 记录待办创建时间

### 数据管理

- [ ] **自定义存储路径** - 支持通过参数或环境变量指定数据文件路径
- [ ] **数据导出** - 支持导出为 CSV、Markdown 等格式
- [ ] **数据备份** - 自动备份历史数据

### 代码质量

- [ ] **错误处理优化** - 使用 `anyhow` 或 `thiserror` 改进错误处理
- [ ] **单元测试完善** - 增加更多测试覆盖
- [ ] **日志记录** - 添加日志功能便于调试

## 📝 开发说明

### 运行测试

```bash
cargo test
```

### 代码格式化

```bash
cargo fmt
```

### 代码检查

```bash
cargo clippy
```

## 📄 License

MIT License

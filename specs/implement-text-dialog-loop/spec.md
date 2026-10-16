# 实现文本对话闭环 Change Spec

- Change ID: `implement-text-dialog-loop`
- Status: `completed`
- Scope: Phase 0-1 minimal text-dialog vertical slice
- Created: `2026-10-16`

## Why

在接入 ASR、TTS 和实时音频前，先用不依赖网络或外部服务的纯文本闭环验证 Rust 运行时的核心语义：身份分配、单一状态所有权、generation 隔离、任务监督、交付确认和历史提交。这样后续媒体与真实 Provider 只能扩展边界，不能绕过已经验证的会话正确性。

## Goals

- 建立可注入且无需外部服务的最小文本对话垂直切片。
- 验证 Actor 单一状态所有权、generation 隔离和受监督任务生命周期。
- 验证独立 Session/Delivery handle 生命周期、有界 pending delivery、取消安全候选接收和迟到结算。
- 独立验证完整身份门控，以及 shutdown 响应必须晚于模型任务释放和 drain。
- 确保乱序或迟到结算时，历史按 `MainRound` 稳定排序并保持幂等。
- 以公共契约、内部状态和错误敏感性证据验收行为；实际测试数量记录在最终验收汇总中。

## What Changes

- 增加 `SessionId`、`MainRound`、`RequestId`、`InputRevision`、`Generation`、`DialogIdentity` 和 `DeliveryIdentity` 等类型化身份。
- 定义可通过构造函数注入的 `DialogEngine`，并提供无需外部 Provider 的 `DeterministicDialogEngine`。
- 由单一 `SessionActor` 持有全部可变会话状态，外部仅通过类型化 handle 和消息与其交互。
- 使用有界 Actor/交付队列、模型任务上限和 `JoinSet` 监督模型任务。
- 新文本输入分配新 generation，替换并取消当前模型任务；迟到结果还需通过身份检查，不能恢复资格。
- 以 Actor 门控的 `DeliveryHandle` 作为文本交付边界；候选成功派发后才能进入待确认集合。
- `DeliveryHandle` 保留至多一个已入队请求的 receiver；取消等待不会丢失已接受的请求或结果，后续调用恢复原请求。
- `SessionHandle` 与 `DeliveryHandle` 具有独立生命周期；只有两个外部通道都关闭或显式 shutdown 才结束 Actor，交付通道关闭后拒绝新输入并清理已失去交付价值的状态。
- pending delivery ledger 上限为 32，容量耗尽时以 typed `SessionError` 拒绝新输入，确认会释放容量；ledger 之外最多保留一个 ready candidate。
- 交付确认前不写入历史；确认提交具有幂等性，同一 round 最多接受一条有效交付记录，`HistorySnapshot` 始终按 `MainRound` 升序。
- 新输入使尚未派发的旧结果失效；已派发候选仍可凭原 `DeliveryIdentity` 迟到结算，但不能恢复旧 generation 的当前资格。
- 将 `DialogEngine` 返回的错误和模型任务 panic 分别映射为交付边界错误，并统计模型任务的完成、取消和失败。
- 提供开发用途的 `src/main.rs` 和 `examples/text_dialog.rs`，演示提交文本、取得候选、确认交付和关闭会话。
- 测试分别观察公共交付契约、内部身份仲裁和关闭响应顺序；CI 显式执行 doctest。

## Non-goals / 范围限制

本 change 不包含以下能力：

- ASR、TTS、音频采集、音频合成、音频播放或实时媒体流。
- 工具调用、RAG、检索、数据库或持久化。
- SIP、RTP、WebRTC 或其他电话与传输集成。
- 多实例部署、跨进程会话所有权、分布式协调或生产服务器。
- 真实远程 Provider、Provider SDK、网络重试、超时路由或模型流式输出。
- benchmark、fuzz target 或独立事件回放框架。
- 接收 ACK 协议、重新派发协议、公共 API 签名变更或额外依赖。

## Design

### 身份、依赖与单一状态所有权

`SessionActor::spawn` 接收固定的 `SessionId` 和构造时注入的 `DialogEngine`。
Actor 为每条被接受的文本分配递增的 round、request、revision 和 generation，
组成包含五个维度的 `DialogIdentity`。交付身份保留 session、round、request
和 revision，generation 决定当前生成资格，但不参与已派发候选的迟到结算。

`DialogRequest` 携带完整身份和不可变 `DialogSnapshot`；快照只包含已确认历史
和当前用户文本。确定性 fake 与测试内可控 fake 实现同一 trait，不绕过 Actor。
Actor 独占当前请求、用户文本、任务、ready/waiting 交付状态、pending ledger
和历史。Handle 通过有界 `mpsc` 请求及 `oneshot` 回复访问它们，不能修改领域状态。

### Admission 与受监督任务

Actor 请求队列容量为 32，Delivery 请求队列容量为 8，模型任务 `JoinSet`
策略上限为 16。`start_dialog` 先回收已完成任务，再检查交付边界、非空输入、
pending ledger 和模型容量，并以 checked arithmetic 分配身份。
拒绝输入不会启动模型任务；容量和身份耗尽通过 typed `SessionError` 返回。

接受新输入时 abort 旧的当前任务，替换当前身份和用户文本，清空尚未派发的
`ready_delivery`，再启动新任务。已派发 ledger、仍等待回复的请求和 handle
内保存的 receiver 不因新 generation 被抹去。

`JoinSet` 是完成、取消和失败的唯一回收路径。成功 join 可计入 completed，
但 `accept_dialog_completion` 必须先比较整个 `DialogIdentity`，才能清除
当前任务引用或发布成功/错误结果。五维中任何一维不匹配，或没有当前请求时，
均不改写当前请求、任务、用户文本、ready/waiting、ledger 或历史。
取消只回收资源，不能代替该身份 guard。当前任务 panic 根据任务 ID 识别，
转为保留原身份的 `DialogTaskFailed`；过期任务不能借失败恢复当前资格。

### 派发、Ledger 与有序提交

Actor 内 `ready_delivery` 是单个 `Option<Result<DeliveryCandidate, DeliveryError>>`，
`waiting_delivery` 是单个可选回复 sender。完成结果有 waiter 时立即发送，
否则替换 ready 槽。成功的 `oneshot::send` 才把候选登记到 pending ledger；
发送失败则把原结果放回 ready 槽。错误结果不会登记为待确认候选或写历史。

Pending ledger 是按 `DeliveryIdentity` 索引的集合，上限为 32。
Admission 在 ledger 已满时返回 `PendingDeliveryCapacityReached`，不启动新工作。
Ledger 之外最多存在一个 ready 结果，不是第二个无界队列；该上限由状态类型
和替换路径证明，公共容量集成测试不被用来声称观察到了内部 ready 槽。

确认由 Actor 串行处理：相同已提交身份返回 `AlreadyCommitted`，同 round
的冲突或未知身份返回 `Rejected`；有效 pending 身份被移除并原子提交用户/助手
文本，返回 `Committed`，同时释放容量。每个 round 最多有一个 exchange。
`DeliveredHistory::commit` 按 `MainRound` 插入有序位置，而不是按确认到达顺序追加；
实时 `HistorySnapshot` 与最终摘要均保持严格升序。
已派发旧候选可迟到结算，但这只提交旧 round 的事实，不改变当前 generation。

### 单个 Receiver 的取消安全接收

`DeliveryHandle` 增加一个
`Option<oneshot::Receiver<Result<DeliveryCandidate, DeliveryError>>>`，
保存至多一个已成功入队的候选请求。此状态只属于接收传输，不转移 Actor 的领域所有权。

当该 Option 为空时，`next_candidate` 创建回复通道并等待请求入队。
入队前取消或发送失败不会保存 receiver；入队成功后在下一个 await 之前
将 receiver 放入 Option，因此不存在已入队却在挂起点丢失接收状态的窗口。
等待按可变引用 poll 保存的 receiver；取消调用 future 不会丢弃它。
后续调用恢复原请求，不重复入队，也不重新派发已接受的候选。

结果尚未发送或已发送但调用方尚未再次 poll 时取消，均可恢复原结果。
成功、typed 生成错误和 reply 关闭完成后都清空 Option；reply 关闭映射为
`DeliveryError::Closed`，生成错误保留原类型和身份。Actor 请求通道关闭时，
新请求返回 `Closed`，不会留下无效接收状态。
已经成功派发的候选即使跨新输入也保留身份和文本，可继续确认并释放容量；
仍未派发的旧结果依 REQ-006 失效。没有引入接收 ACK 或修改公共 API 签名。

### 独立 Handle 生命周期与关闭顺序

Actor 分别记录 Session 与 Delivery 请求通道是否开放。只释放 Session handle
不会结束 Actor；Delivery 仍可取得随后完成的结果并确认。
释放整个 Delivery handle 与取消一次等待不同：receiver 和外部 sender 一并释放，
Actor 关闭交付边界，abort 当前模型任务，清除当前请求/用户文本、ready、
waiter 和未确认 ledger，保留已提交历史。后续输入直接返回 `DeliveryClosed`，
即使 Actor 尚未处理通道关闭分支也不得启动模型任务。

两个外部通道均关闭时 Actor 结束；显式 shutdown 无论 Delivery 是否开放都结束
Actor。结束顺序固定为：退出接收循环、`abort_all`、drain `JoinSet` 并完成记账、
构造历史与任务摘要、最后发送 shutdown 回复。清理未完成时回复必须仍 pending；
模型任务不持有保活 Actor 的外部请求 sender。

## Failure Handling

- 空输入、关闭边界、任务/ledger 容量耗尽及身份溢出均使用 typed `SessionError`。
- 当前生成错误和任务 panic 分别通过 `DialogFailed` 与 `DialogTaskFailed` 到达交付边界，不提交历史。
- 接收等待取消保留请求；完成错误清理 receiver；整个 handle 关闭清理未确认状态，不伪造交付成功。
- 身份校验与任务取消独立，shutdown 回复与最终任务完成的证据也分别观察。

## Compatibility

公共构造、提交、取候选、确认及关闭签名保持不变，不涉及持久化迁移。
候选接收取消后恢复原请求，不改变完整身份门控、已派发候选迟到结算或关闭响应前清理的契约。

## Impact

- Cargo：
  - `Cargo.toml`：引入 Tokio 的 `macros`、`rt`、`sync`、`time` 能力及 `thiserror`。
  - `Cargo.lock`：锁定上述依赖及其传递依赖。
- Rust 模块：
  - `src/domain.rs`：类型化身份及 Dialog/Delivery 身份转换。
  - `src/dialog.rs`：`DialogEngine`、不可变请求/快照、输出、错误和确定性 fake。
  - `src/history.rs`：已交付 exchange、按 `MainRound` 排序的只读历史快照和 Actor 内部提交账本。
  - `src/delivery.rs`：交付候选、确认结果、交付错误和保留单个 receiver 的 `DeliveryHandle`。
  - `src/session.rs`：`SessionActor`、独立 handle 生命周期、任务监督、generation 替换、有界 pending delivery、交付仲裁、关闭和摘要。
  - `src/lib.rs`：模块声明和公共 API re-export。
  - `src/main.rs`：确定性文本闭环的开发 composition root。
- 可运行示例：
  - `examples/text_dialog.rs`：与开发 binary 等价的最小公共 API 演示。
- 测试与 CI：
  - `tests/text_dialog_loop.rs`：15 项公共 API 集成测试及测试内可控 fake。
  - `src/delivery.rs`：6 项内联 unit test，覆盖取消边界、错误恢复和接收状态清理。
  - `src/session.rs`：3 项内联 unit test，覆盖 ready 失效、完整身份门控和关闭回复顺序；包含 1 项公共 API doctest。
  - `.github/workflows/ci.yml`：格式、Clippy、all-targets 测试和独立 doctest 步骤。
- 状态与开发文档：
  - `README.md`：Phase 0-1 已实现范围、取消安全接收、开发入口和明确未实现能力。
  - Rust API 文档与 `examples/text_dialog.rs`：具体公共 API 用法和可运行示例。
  - `docs/spec.md`：稳定架构、不变量、边界所有权和阶段规划。
  - `docs/development.md`、`docs/testing.md`、`docs/provider-adapters.md`：可复用的组合、验证和适配原则，不承担当前 API、内部数值或测试数量清单。
- Change 记录：
  - `specs/implement-text-dialog-loop/spec.md`
  - `specs/implement-text-dialog-loop/tasks.md`
  - `specs/implement-text-dialog-loop/checklist.md`

## Requirements

### REQ-001: 类型化身份

运行时应使用互不混淆的 Rust newtype 表示 session、round、request、input revision 和 generation。`DialogIdentity` 应携带这五个维度，`DeliveryIdentity` 应从已生成结果中保留交付结算所需的 session、round、request 和 input revision。

#### Scenario: 接受新的文本输入

- **WHEN** 会话接收一条非空文本且交付边界仍然开放
- **THEN** Actor 为其分配严格递增且不复用的 `MainRound`、`RequestId`、`InputRevision` 和 `Generation`
- **THEN** 返回的 `DialogIdentity` 与传给 `DialogEngine` 的请求身份完全一致

#### Scenario: 生成交付身份

- **WHEN** 当前 `DialogIdentity` 的模型结果被 Actor 接受
- **THEN** Actor 从中构造对应的 `DeliveryIdentity`
- **THEN** 交付确认不依赖可互换的裸整数或字符串

### REQ-002: DialogEngine 注入与确定性 fake

`SessionActor::spawn` 应通过构造参数接收一个实现 `DialogEngine` 的稳定依赖。`DialogEngine` 应消费包含身份和不可变 `DialogSnapshot` 的 `DialogRequest`，并异步返回类型化输出或错误。

#### Scenario: 使用确定性开发实现

- **WHEN** composition root 注入 `DeterministicDialogEngine`
- **THEN** 输入文本在无网络、凭据或外部 Provider 的条件下生成固定前缀响应
- **THEN** 该输出仍须经过与其他 `DialogEngine` 相同的 Actor 和交付边界

#### Scenario: 使用测试内可控实现

- **WHEN** 测试注入可暂停、失败、panic 或保持 pending 的 `DialogEngine`
- **THEN** 无需修改领域类型或 Actor 分支即可控制任务完成顺序
- **THEN** 所有结果继续携带 Actor 分配的身份

### REQ-003: Actor 单一所有权与有界并发

一个会话的 generation、当前请求、当前用户文本、待派发结果、待确认交付和已交付历史应只由 `SessionActor` 修改。`SessionHandle` 和 `DeliveryHandle` 只能通过有界 Tokio channel 与 Actor 通信。

#### Scenario: 创建会话

- **WHEN** 调用 `SessionActor::spawn`
- **THEN** 创建容量为 32 的 Actor 消息队列和容量为 8 的交付请求队列
- **THEN** 模型任务由容量策略为 16 的 `JoinSet` 集合监督，而不是成为 detached task

#### Scenario: 外部读取或确认状态

- **WHEN** 调用方提交文本、读取历史、请求候选、确认交付或关闭会话
- **THEN** handle 通过 `mpsc` 和 `oneshot` 请求 Actor 执行操作
- **THEN** 调用方不能直接取得或修改 Actor 的内部可变状态

### REQ-004: Generation 替换、取消与身份隔离

每条被接受的新文本输入应创建新的 generation，并替换当前模型工作。取消只用于回收资源；结果是否仍然有效应由 Actor 对完整 `DialogIdentity` 的比较决定。

#### Scenario: 新输入替换 pending 工作

- **WHEN** 旧模型任务尚未完成时接受新文本
- **THEN** Actor abort 旧任务并启动携带新身份的任务
- **THEN** 旧任务即使迟到也不能产生交付候选或写入历史

#### Scenario: 连续替换模型工作

- **WHEN** 会话连续提交多条替换输入且被取消任务得到调度和回收
- **THEN** `JoinSet` 记录并清理被 abort 的任务
- **THEN** 最新任务仍可完成，任务摘要准确反映 started、completed、aborted 和 failed 数量

#### Scenario: 独立校验完整身份

- **WHEN** 完成事件的 session、round、request、input revision 或 generation 任一维度独立不匹配，或 Actor 没有当前请求
- **THEN** 无论事件为成功还是生成错误，Actor 都不发布结果、不改写当前任务/请求/用户文本、ready/waiting、pending ledger 或历史
- **WHEN** 完成事件完整匹配当前身份
- **THEN** 成功和生成错误在有 waiter 或仅有 ready 槽时均按现有交付边界传播
- **THEN** 验收通过内联受控完成事件独立观察身份 guard，不把旧任务被 abort 当作完整身份门控的证明

### REQ-005: Actor 门控交付与历史提交

模型成功输出只应成为 `DeliveryCandidate`，不能直接成为已交付历史。候选必须成功越过 `DeliveryHandle::next_candidate` 边界，再由 Actor 接受其 `DeliveryIdentity` 的确认后提交。

#### Scenario: 确认前读取历史

- **WHEN** 模型已生成候选但交付方尚未确认
- **THEN** `SessionHandle::history` 和最终 `SessionSummary` 中均不得出现该 exchange

#### Scenario: 首次确认与重复确认

- **WHEN** 已派发候选第一次以原身份确认
- **THEN** Actor 原子提交用户文本和助手文本并返回 `Committed`
- **WHEN** 同一身份再次确认
- **THEN** Actor 返回 `AlreadyCommitted` 且历史不重复

#### Scenario: 未知或冲突身份

- **WHEN** 确认的身份不在待确认集合中，或其 round 已有其他有效提交
- **THEN** Actor 返回 `Rejected`
- **THEN** 不新增历史记录

### REQ-006: 未派发失效与已派发迟到结算

Actor 应区分仍留在内部的结果与已经成功发送给交付方的候选。新输入可使前者失效，但不能抹去后者已经跨越交付边界的事实。

#### Scenario: 新输入到达前旧结果尚未派发

- **WHEN** 旧模型结果已完成并暂存在 Actor 内，随后接受新文本
- **THEN** Actor 清除旧的 ready result
- **THEN** 交付方只能取得当前 generation 的候选

#### Scenario: 新输入到达前旧候选已经派发

- **WHEN** 旧候选已成功发送并登记在待确认集合，随后接受并派发新候选
- **THEN** 旧候选仍可使用原 `DeliveryIdentity` 迟到提交
- **THEN** 该结算只增加原 exchange 的历史事实，不恢复旧 generation 的当前资格

### REQ-007: 模型任务生命周期与错误传播

Actor 应监督每个模型任务，在替换、显式关闭或所有外部 handle 被释放时收敛任务，并把可观察失败送到交付边界。

#### Scenario: DialogEngine 返回错误

- **WHEN** 当前 `DialogEngine` future 返回 `DialogError`
- **THEN** `DeliveryHandle::next_candidate` 返回包含原 `DialogIdentity` 的 `DeliveryError::DialogFailed`

#### Scenario: DialogEngine 任务 panic

- **WHEN** 当前模型任务 panic
- **THEN** Actor 将 join failure 转为包含原身份的 `DeliveryError::DialogTaskFailed`
- **THEN** `SessionSummary.model_tasks_failed` 增加

#### Scenario: 显式关闭 pending 会话

- **WHEN** 调用 `SessionHandle::shutdown` 且模型任务仍 pending
- **THEN** Actor abort、释放并 drain 受监督任务，完成任务记账后才完成关闭响应
- **THEN** 释放和 drain 尚未完成时，shutdown 回复仍未完成
- **THEN** 摘要记录任务已取消而不是已完成或已失败

#### Scenario: 独立观察关闭先后

- **WHEN** 验收将 pending future 保持在可控状态，手动 poll Actor 的 shutdown 路径
- **THEN** drain 前回复 receiver 仍为空，释放后才可取得关闭回复和正确摘要
- **THEN** 公共 API 测试在 `shutdown` 返回后、`SessionTask::wait` 前检查释放信号，不用最终任务完成后的清理代替回复先后证据

#### Scenario: 所有外部 handle 被释放

- **WHEN** `SessionHandle` 和 `DeliveryHandle` 都被释放
- **THEN** Actor 不被自身模型任务永久保活
- **THEN** pending 模型 future 被释放且 `SessionTask` 可完成

### REQ-008: 开发入口

仓库应提供一个开发 binary 和一个可运行 example，使用公共 API 展示完整的确定性文本交付闭环。

#### Scenario: 运行开发入口

- **WHEN** 执行 `cargo run` 或 `cargo run --example text_dialog`
- **THEN** composition root 注入 `DeterministicDialogEngine`
- **THEN** 程序提交 `hello`、取得并确认候选、输出 `Echo: hello`、关闭 Actor 并等待任务结束

### REQ-009: 测试证据

当前垂直切片应以可复核、离线且受控的证据证明公共跨模块契约与 Actor 内部不变量。
测试应观察身份、替换、交付、取消恢复、关闭顺序、错误传播、容量和历史排序，
不能以用例数量或最终清理代替相应行为断言。实际数量作为最终验收事实记录。

#### Scenario: 执行文本闭环集成测试

- **WHEN** 执行 `cargo test --test text_dialog_loop`
- **THEN** 测试从公共 API 观察确认前历史、幂等确认、替换、任务回收、关闭、fake、迟到结算、错误/panic、handle 生命周期、容量、取消恢复和乱序确认

#### Scenario: 执行内联 unit test

- **WHEN** 执行 `cargo test --lib`
- **THEN** Delivery 内联测试分别控制入队前、入队后发送前、发送后未再次 poll 的取消，以及错误和通道关闭
- **THEN** Session 内联测试独立控制 ready 失效、完整身份各维度和 shutdown 回复前 drain

#### Scenario: 执行公共 API doctest

- **WHEN** 执行 `cargo test --doc --all-features`
- **THEN** `SessionActor::spawn` 文档中的文本交付示例通过编译检查

#### Scenario: 检验证据敏感性

- **WHEN** 在隔离临时副本检验回归是否能检测其宣称的不变量
- **THEN** 旧接收实现不能通过全部取消回归；删除完整身份 guard 或把 shutdown 回复移到 abort/drain 前时，相应断言必须失败
- **THEN** 本 change 只记录实验结果，不提交临时实验、机密标识或本机路径

### REQ-010: 项目功能状态

项目 README 应准确标记 Phase 0-1 最小文本对话切片的当前能力和运行入口，
具体公共 API 用法由代码文档与可运行示例承担。工程指南只承担稳定原则，
不要求 Provider guide 维护当前 API 或实现状态清单。

#### Scenario: 阅读项目入口

- **WHEN** 开发者查看 `README.md` 或文档索引
- **THEN** 能从 README 确认类型化身份、单一所有者 Actor、确定性 fake、取消安全候选接收、独立 handle 生命周期、有界交付和确认历史已经实现
- **THEN** 能确认语音、工具、RAG、持久化、电话和生产部署尚未实现

#### Scenario: 查阅公共 API 示例

- **WHEN** 开发者查看 Rust API 文档或 `examples/text_dialog.rs`
- **THEN** 能使用当前公共 API 完成提交、取候选、确认、关闭和等待任务
- **THEN** `next_candidate` 的代码文档说明取消前后恢复和整个 handle 关闭的区别

#### Scenario: 阅读工程与 Provider 指南

- **WHEN** 开发者查看开发、测试或 Provider 适配指南
- **THEN** 文档描述可复用的构造注入、Actor 正确性所有权、typed 边界、取消/身份验证和测试方法
- **THEN** 指南不把规划中的适配职责表当作已实现 API 清单；具体设计、数值、测试名称与结果由本 change 承担

### REQ-011: 验证基线

仓库验证基线应包含格式、严格 Clippy、所有 target 测试和独立 doctest。
默认测试应离线、受控且可重复；验证应检查行为与失败敏感性，不把固定测试数量
作为长期行为要求。

#### Scenario: CI 验证分支

- **WHEN** CI 处理 pull request 或 `main` push
- **THEN** 运行 `cargo fmt --check`
- **THEN** 运行 `cargo clippy --all-targets --all-features -- -D warnings`
- **THEN** 运行 `cargo test --all-targets --all-features` 和 `cargo test --doc --all-features`

#### Scenario: 评估测试范围

- **WHEN** 评估当前文本闭环的测试与能力范围
- **THEN** 验收覆盖公共契约、内部不变量、取消恢复和关闭先后，并在完成记录中如实列出实际测试数量、入口和静态检查结果
- **THEN** 不要求 benchmark、fuzz target、真实 Provider 或音频实现，也不得声称这些能力已存在或已通过验证

### REQ-012: 独立 handle 生命周期

`SessionHandle` 与 `DeliveryHandle` 应分别代表独立的外部请求通道。仅关闭 Session 请求通道时，Delivery 请求通道仍可取得模型完成后派发的候选，并确认已经派发的候选。Actor 只有在两个外部通道都关闭或收到显式 shutdown 时才结束。

#### Scenario: 只释放 SessionHandle

- **WHEN** 所有 `SessionHandle` 被释放，但至少一个 `DeliveryHandle` 仍然开放
- **THEN** Actor 和仍有交付价值的受监督模型任务继续运行
- **THEN** `DeliveryHandle` 仍可取得随后派发的候选，并确认已派发候选

#### Scenario: 先释放 DeliveryHandle

- **WHEN** 所有 `DeliveryHandle` 被释放，但 `SessionHandle` 仍然开放
- **THEN** Actor 将交付边界标记为关闭，abort 当前模型任务，丢弃 ready candidate，并清空尚未确认的 pending delivery ledger
- **THEN** 已提交历史保持不变
- **THEN** 后续 `submit_text` 确定性返回 `SessionError::DeliveryClosed`，且不分配新模型工作或启动模型任务

#### Scenario: 结束 Actor

- **WHEN** Session 与 Delivery 两个外部通道都关闭
- **THEN** Actor 自动收敛受监督任务并结束
- **WHEN** `SessionHandle::shutdown` 被显式调用
- **THEN** 无论 Delivery 请求通道是否仍开放，Actor 都收敛受监督任务并结束

### REQ-013: 有界 pending delivery ledger

Actor 中已派发但未确认的 pending delivery ledger 上限应为 32。Ledger 之外最多额外保留一个尚未派发的 ready candidate，所有容量结果都应通过 typed error 确定性暴露。

#### Scenario: Pending delivery 达到上限

- **WHEN** pending delivery ledger 已包含 32 个已派发且未确认的候选
- **THEN** 新的 `submit_text` 确定性返回 `SessionError::PendingDeliveryCapacityReached`
- **THEN** Actor 不为该输入启动模型任务，pending ledger 也不超过 32

#### Scenario: 确认释放容量

- **WHEN** 对 pending delivery ledger 中的身份完成首次确认
- **THEN** Actor 从 ledger 移除该 pending entry 并释放一个容量
- **THEN** 后续新输入可以再次被接受；未知身份或重复确认不会错误消耗容量

#### Scenario: 限制 ready candidate

- **WHEN** 模型输出已完成但尚未跨越 Delivery 边界
- **THEN** Actor 最多保留一个 ready candidate
- **THEN** ready candidate 不计入 32 项 pending delivery ledger，但不得形成第二个无界缓冲区

### REQ-014: 稳定历史顺序

每次读取 `HistorySnapshot` 或最终 `SessionSummary` 时，已提交 exchange 应始终按照 `MainRound` 严格升序排列，而不是按照交付确认到达顺序排列。

#### Scenario: 乱序确认候选

- **WHEN** 多个已派发候选按照与 `MainRound` 相反的顺序确认
- **THEN** 每次返回的 `HistorySnapshot` 仍按 `MainRound` 升序排列
- **THEN** 每个 round 仍最多出现一条已提交 exchange

#### Scenario: 迟到结算旧 round

- **WHEN** 较新的 round 已提交后，较旧的已派发候选才完成确认
- **THEN** 旧 exchange 按其 `MainRound` 进入确定位置
- **THEN** 迟到结算不会使历史暴露确认顺序或改变既有排序规则

### REQ-015: 取消安全的候选接收

取消 `DeliveryHandle::next_candidate` 的等待 future 不应丢失已成功入队的请求
或其结果。同一 handle 后续调用应恢复原 receiver，而不是重复入队。
完成结果后接收状态应清空；取消单次等待不等于释放整个 handle。

#### Scenario: 入队前取消

- **WHEN** Delivery 请求队列已满，`next_candidate` 尚未成功入队就被取消
- **THEN** handle 不保存无效 receiver，也不遗留候选请求
- **THEN** 容量可用后后续调用可以新建请求；请求通道关闭时返回 typed `DeliveryError::Closed`

#### Scenario: 入队后、结果发送前取消

- **WHEN** 候选请求已入队但 Actor 尚未发送结果，调用方取消等待
- **THEN** 原 receiver 仍然开放，后续调用继续等待同一请求且不额外入队
- **THEN** 原结果到达后返回原身份与文本，接收状态清空，下一次调用可发起新请求

#### Scenario: 结果发送后、再次 Poll 前取消

- **WHEN** Actor 已成功发送候选，调用方尚未再次 poll 就取消等待
- **THEN** 原候选不会因调用 future 被丢弃而丢失
- **THEN** 后续调用取得原身份、用户文本和助手文本，不重复入队或派发

#### Scenario: Typed 错误与通道关闭后恢复

- **WHEN** 已入队等待被取消，随后恢复生成错误或已关闭的 reply，或这些结果在取消前已到达
- **THEN** 生成错误保留原 typed error 和身份；reply 关闭返回 `DeliveryError::Closed`
- **THEN** 完成后清空接收状态，请求通道仍开放时下一次调用可以新建请求
- **WHEN** Actor 请求通道已关闭
- **THEN** 后续调用返回 `Closed`，不留下不可恢复的 receiver

#### Scenario: 跨新输入恢复与结算

- **WHEN** 旧候选已派发，等待被取消后会话接受新输入
- **THEN** 同一 handle 仍可恢复旧候选的原身份和文本，不等待新模型结果或恢复旧 generation 资格
- **THEN** 确认前历史不变；首次确认提交原 exchange，重复确认返回 `AlreadyCommitted`
- **THEN** 有效确认释放 pending 容量，达到 32 项时拒绝新输入，释放后可重新接受输入

#### Scenario: 释放整个 DeliveryHandle

- **WHEN** 调用方释放整个 handle，而不是只取消一次候选等待
- **THEN** 不再保留该 handle 的 receiver 或承诺恢复结果，Actor 按 REQ-012 关闭交付边界
- **THEN** 未确认 ledger、ready 和 waiter 被清理，无交付价值的模型任务被取消，已提交历史不变
- **THEN** 保留的 Session handle 提交新输入得到 `SessionError::DeliveryClosed`，两个外部通道都关闭后 Actor 收敛结束

## Acceptance Summary

- `cargo test --all-targets --all-features`：9 unit（6 delivery + 3 session）与 15 integration 通过。
- `cargo test --doc --all-features`：1 doctest 通过。
- `cargo fmt --check`、严格 Clippy 与 `git diff --check` 验收通过。
- `cargo run` 和 `cargo run --example text_dialog` 均输出 `Echo: hello`。
- Delivery 的 6 项回归在旧接收实现上为 2 通过、4 失败，保留 receiver 后为 6 通过。
- 删除完整身份 guard 的隔离临时副本触发身份单测断言失败，退出码 101。
- 把 shutdown 回复提前到 abort/drain 前的隔离临时副本触发关闭顺序单测断言失败，退出码 101。
- 旧的未派发失效集成证据无法确定 Actor 已完成但尚未派发；最终由受控内联 unit test 直接证明 ready 槽被新输入清除。
- 测试名称、行为断言与证据边界见 `checklist.md`。

# 任务列表

## 1. 核心领域与 Dialog/History `[REQ-001, REQ-002, REQ-005, REQ-014]`

- [x] 定义 `SessionId`、`MainRound`、`RequestId`、`InputRevision`、`Generation`、`DialogIdentity` 和 `DeliveryIdentity`。
- [x] 定义不可变 `DialogRequest`、`DialogSnapshot`、`DialogOutput`、`DialogError` 和可注入 `DialogEngine`。
- [x] 实现无需网络或外部 Provider 的 `DeterministicDialogEngine`。
- [x] 实现 `DeliveredExchange`、`HistorySnapshot` 和 Actor 内部幂等历史账本，每个 round 最多提交一次。
- [x] 按 `MainRound` 插入有序历史，使乱序确认和迟到结算后的实时快照与最终摘要始终升序。
- [x] 在 `src/lib.rs` 暴露当前文本切片所需的公共类型。

## 2. Actor、任务监督与有界交付 `[REQ-003, REQ-004, REQ-005, REQ-006, REQ-007, REQ-012, REQ-013]`

- [x] 实现单一状态所有者 `SessionActor`、`SessionHandle` 和 `SessionTask`；Actor/Delivery 请求队列容量分别为 32/8。
- [x] 实现模型任务上限 16、`JoinSet` 监督、替换 abort、结束时 drain 和任务摘要。
- [x] 在生成完成入口先检查完整五维身份，再修改当前任务或发布结果；取消不是唯一正确性机制。
- [x] 新输入清除未派发 ready 结果；已派发候选仍按原身份迟到结算，不恢复旧 generation。
- [x] 实现候选派发、成功发送后登记 pending、发送失败回填 ready、Actor 门控确认和历史提交。
- [x] 将 pending ledger 限制为 32；已满时拒绝新输入且不启动任务，首次有效确认释放容量。
- [x] 将 Actor 的 ready 结果实现为单个 Option；以状态类型和替换路径证明 ledger 之外最多一个 ready，不声称集成测试观察了该内部上限。
- [x] 将 Dialog 错误和当前任务 panic 映射到保留原身份的 typed Delivery 错误。
- [x] 分离 Session 与 Delivery 外部通道生命周期，只在两个通道均关闭或显式 shutdown 时结束 Actor。
- [x] 整个 Delivery handle 关闭时 abort 无交付价值的工作，清除当前请求、ready、waiter 和 pending，保留已提交历史；后续输入返回 `DeliveryClosed`。
- [x] 固定显式关闭顺序为 abort、释放并 drain、任务记账与摘要、最后回复；模型任务不保活外部通道。

## 3. 取消安全候选接收 `[REQ-005, REQ-006, REQ-012, REQ-013, REQ-015]`

- [x] 在 `DeliveryHandle` 保存单个 `Option<oneshot::Receiver<Result<DeliveryCandidate, DeliveryError>>>`，不改公共签名或引入接收 ACK。
- [x] 入队前取消不保存 receiver；成功入队后、下一个 await 前保存 receiver。
- [x] 入队后发送前及发送后未再次 poll 的取消均保留原请求，后续调用恢复而不重复入队。
- [x] 完成成功结果、typed 生成错误或 reply 关闭后清空 receiver；请求通道关闭时返回 `Closed`。
- [x] 保留已派发候选跨新输入恢复、确认前历史不变、幂等确认及容量释放的契约。
- [x] 区分取消一次等待与释放整个 handle；后者沿 Actor 的交付关闭路径清理未确认状态。

## 4. 确定性回归与证据敏感性 `[REQ-001, REQ-002, REQ-004, REQ-005, REQ-006, REQ-007, REQ-009, REQ-012, REQ-013, REQ-014, REQ-015]`

- [ ] 以公共 API 集成测试覆盖确认前历史、幂等确认、替换与回收、显式关闭、确定性 fake、迟到结算、错误/panic、独立及全部 handle 关闭、容量和有序历史。
- [ ] 修正旧 `undispatched_completed_output_is_invalidated_by_new_input` 集成证据无法确定“已完成但未派发”的问题；以同名 Session 内联 unit test 直接控制并检查 ready 槽失效。
- [ ] 增加 6 项 Delivery 内联 unit test，手动控制入队前、入队后发送前、发送后取消，以及 typed error、reply 关闭和请求通道关闭恢复。
- [ ] 核对上述 6 项回归在旧接收实现上 2 通过、4 失败，保留 receiver 后 6 通过。
- [ ] 增加 `canceled_delivery_retries_preserve_candidates_and_release_capacity`，观察回复 wake 后取消、跨新输入恢复、32 项容量、释放容量和逐项幂等结算。
- [ ] 增加 `dialog_completions_require_every_current_identity_field`，独立注入五维不匹配、无当前请求及匹配的成功/错误完成事件，同时覆盖 ready/waiter 分支。
- [ ] 增加 `shutdown_reply_waits_for_pending_model_task_drain`，在未调度 drain 的受控点直接检查 shutdown 回复仍为空，释放后核对回复和摘要。
- [ ] 在公共关闭测试中于 `shutdown` 返回后、`task.wait` 前检查 pending future 释放信号。
- [ ] 在隔离临时副本删除完整身份 guard，身份单测断言失败，退出码 101。
- [ ] 在隔离临时副本将 shutdown 回复移到 abort/drain 前，关闭顺序单测断言失败，退出码 101。

## 5. 入口、API 文档与指南边界 `[REQ-002, REQ-008, REQ-009, REQ-010, REQ-011, REQ-015]`

- [x] 完成 `src/main.rs` 和 `examples/text_dialog.rs` 的确定性开发闭环。
- [x] 在 `SessionActor::spawn` 保留 1 项公共 API doctest，覆盖提交、取候选、确认、关闭和等待任务。
- [x] 在 `DeliveryHandle::next_candidate` 代码文档说明取消安全接收、跨新输入恢复与整个 handle 关闭的区别。
- [ ] README 记录 Phase 0-1 当前能力、运行入口，以及 Provider、音频、工具、RAG、持久化、电话和生产部署的范围限制。
- [x] 核对 `docs/spec.md` 的稳定所有权、generation、交付与关闭契约。
- [x] 核对开发、测试和 Provider 指南只承担可复用原则，具体 API、内部设计、数值、测试名称/数量与结果归本 change 和代码示例所有。
- [ ] 在 CI 中显式执行格式、严格 Clippy、all-targets 测试及独立 doctest。

## 6. 最终验收 `[REQ-003, REQ-004, REQ-006, REQ-007, REQ-009, REQ-010, REQ-011, REQ-012, REQ-013, REQ-014, REQ-015]`

- [ ] 通过 `cargo test --all-targets --all-features`：9 unit（6 delivery + 3 session）、15 integration。
- [ ] 通过 `cargo test --doc --all-features`：1 doctest。
- [ ] 通过 `cargo fmt --check`、`cargo clippy --all-targets --all-features -- -D warnings` 和 `git diff --check`。
- [ ] 验证开发 binary 与 example，二者均输出 `Echo: hello`。
- [ ] 对照源码、实际测试名称与验收结果复核每个 checkpoint，分开标明代码证据、内联单测、公共 API 集成和变异实验。
- [ ] 完成 REQ-001 至 REQ-015 的需求、Design、任务与验收映射，测试数量作为结果记录而非行为要求。
- [ ] 检查文档与实验记录不携带机密标识、本机绝对路径、临时实验文件或凭据。

## 任务依赖

- 任务 2 依赖任务 1 的身份、Dialog 和 History 契约。
- 任务 3 依赖任务 2 的交付请求与 Actor 生命周期，恢复请求不得改变已派发结算语义。
- 任务 4 依赖任务 1 至任务 3；受影响的回归先形成失败证据，再验收实现与变异敏感性。
- 任务 5 依赖已经稳定的实现和测试边界，任务 6 依赖任务 1 至任务 5 的全部最终证据。
- 共享运行链路的任务按上述依赖串行验收。

# 验收清单

## 集成测试证据

- [ ] `[REQ-005]` 待验证目标：`history_remains_unchanged_before_delivery_confirmation` 应证明候选确认前，实时历史和最终摘要均不写入 exchange。
- [ ] `[REQ-005]` 待验证目标：`delivery_confirmation_commits_exchange_exactly_once` 应证明首次确认提交、重复确认返回 `AlreadyCommitted` 且历史不重复。
- [ ] `[REQ-004]` 待验证目标：`delayed_older_generation_is_rejected_after_new_input` 观察新候选身份/文本、旧任务响应通道已关闭、没有额外旧输出且历史不含旧结果；该测试应证明替换取消的公共行为，不单独应证明完整五维身份 guard。
- [ ] `[REQ-004, REQ-007]` 待验证目标：`repeated_replacement_does_not_exhaust_model_capacity` 应证明连续替换可回收旧任务并保留最新任务容量，摘要记录 32 次启动和 31 次取消。
- [ ] `[REQ-007]` 待验证目标：`shutdown_waits_for_deliberately_pending_model_task` 在 `shutdown` 返回后、`task.wait` 前检查 pending future 的释放信号；最终摘要为 started=1、completed=0、aborted=1、failed=0，不只观察最终清理。
- [ ] `[REQ-001, REQ-002, REQ-005]` 待验证目标：`deterministic_fake_flow_requires_no_external_provider` 应证明身份从 1 开始分配、确定性 fake 无外部依赖、确认后历史包含一条 exchange。
- [ ] `[REQ-006]` 待验证目标：`late_confirmation_settles_an_already_dispatched_round` 应证明已派发旧候选可在新输入后按原身份迟到结算。
- [ ] `[REQ-007]` 待验证目标：`dialog_error_reaches_the_delivery_boundary` 应证明 `DialogError` 以保留原身份的 `DeliveryError::DialogFailed` 到达交付边界。
- [ ] `[REQ-007]` 待验证目标：`panicking_dialog_task_reaches_the_delivery_boundary` 应证明任务 panic 转为 `DeliveryError::DialogTaskFailed` 并计入 failed。
- [ ] `[REQ-007, REQ-012]` 待验证目标：`dropping_all_handles_stops_a_pending_model_task` 应证明释放全部外部 handle 后 Actor 不被 pending 模型任务永久保活，future 被释放且摘要计入取消。
- [ ] `[REQ-012]` 待验证目标：`dropping_session_handle_preserves_delivery_settlement` 应证明只释放 `SessionHandle` 后，Delivery 通道仍可取得模型完成后派发的候选并完成确认。
- [ ] `[REQ-012, REQ-015]` 待验证目标：`dropping_delivery_handle_closes_submission_and_stops_model_work` 覆盖整个 handle 先关闭后新输入返回 `DeliveryClosed` 且 started=0，以及已有 pending 模型 future 在关闭后释放且 aborted=1；不声称该测试直接检查 ready 或 ledger 清空。
- [ ] `[REQ-013]` 待验证目标：`pending_delivery_capacity_is_bounded_and_released_by_confirmation` 派发 32 个未确认候选后观察容量拒绝，确认后再次接受并派发，摘要 started=33；不声称该公共 API 测试观察了内部 ready 上限。
- [ ] `[REQ-005, REQ-006, REQ-013, REQ-015]` 待验证目标：`canceled_delivery_retries_preserve_candidates_and_release_capacity` 用 Actor 回复 wake 确认发送后、未再次 poll 前取消；跨新输入恢复原候选身份/文本，确认前历史为空，32 项时拒绝输入，确认释放容量、重复确认幂等，恢复后的全部候选均可结算；摘要 started=completed=33、aborted=failed=0。
- [ ] `[REQ-014]` 待验证目标：`reverse_confirmation_preserves_main_round_history_order` 应证明按相反顺序确认候选时，实时历史和最终摘要仍按 `MainRound` 升序。

## Delivery 内联单测

- [ ] `[REQ-015]` 待验证目标：`delivery::tests::cancellation_before_enqueue_allows_a_fresh_candidate_request` 先填满请求队列再取消尚未入队的等待，释放容量后观察新请求和结果；没有遗留候选请求。
- [ ] `[REQ-015]` 待验证目标：`delivery::tests::cancellation_after_enqueue_resumes_the_original_request` 在入队后、发送前取消，检查原 reply 未关闭，恢复时不额外入队；接收原结果后可以发起新请求。
- [ ] `[REQ-015]` 待验证目标：`delivery::tests::cancellation_after_reply_preserves_candidate_identity_and_text` 成功发送后、未再次 poll 前取消，恢复得到同一完整候选且无额外请求，下一次可以新建请求。
- [ ] `[REQ-015]` 待验证目标：`delivery::tests::dialog_error_after_cancellation_clears_the_candidate_request` 分别控制错误在取消前/后发送，恢复保留原 `DialogFailed` 类型、身份和来源，完成后可新建请求。
- [ ] `[REQ-015]` 待验证目标：`delivery::tests::reply_close_after_cancellation_clears_the_candidate_request` 分别控制 reply 在取消前/后关闭，恢复返回 `Closed`，完成后仍能在开放请求通道中新建请求。
- [ ] `[REQ-015]` 待验证目标：`delivery::tests::request_channel_close_after_cancellation_returns_closed` 取消后关闭请求通道和 reply，两次后续调用都返回 `Closed`，没有遗留请求。

## Session 内联单测

- [ ] `[REQ-006, REQ-009]` 待验证目标：`session::tests::undispatched_completed_output_is_invalidated_by_new_input` 从确定存在旧 ready 结果的受控 Actor 状态提交新输入，直接检查 ready 已清空；取代旧集成测试无法确定“已完成但未派发”的无效证据。
- [ ] `[REQ-004, REQ-009]` 待验证目标：`session::tests::dialog_completions_require_every_current_identity_field` 分别只改变 session、round、request、revision、generation，另覆盖无当前请求及完整匹配；每个场景均测试成功/生成错误与 ready/waiter 两种路径。不匹配时当前任务 ID、请求、用户文本、ready/waiting、pending 和历史不变；匹配时成功/错误按边界传播。
- [ ] `[REQ-007, REQ-009]` 待验证目标：`session::tests::shutdown_reply_waits_for_pending_model_task_drain` 在 shutdown 入队后不让 drain 得到调度，手动 poll Actor，直接检查回复仍为空；模型 future 释放后才取得回复和 started=1、completed=0、aborted=1、failed=0 的摘要。

## 代码与边界证据

- [ ] `[REQ-001]` 待验证目标：`src/domain.rs` 定义互不混淆的 newtype 和完整 Dialog/Delivery 身份；`ActorState::start_dialog` 使用 checked arithmetic 分配严格递增身份，`DialogRequest` 保存 Actor 返回的同一身份。
- [ ] `[REQ-002]` 待验证目标：`DialogEngine` 通过构造函数注入；确定性 fake 和测试内 fake 使用同一 trait，领域逻辑不依赖具体 Provider。
- [ ] `[REQ-003]` 待验证目标：`src/session.rs` 的 Actor/Delivery 队列容量为 32/8，模型任务策略上限为 16；`ActorState` 独占领域可变状态，`JoinSet` 监督所有模型任务，handle 使用有界 `mpsc` 与 `oneshot` 请求。
- [ ] `[REQ-004, REQ-007]` 待验证目标：`accept_dialog_completion` 在改变当前任务或发布结果前比较完整身份；`record_model_task_result` 对 panic 检查当前任务 ID，取消/完成/失败各自记账。
- [ ] `[REQ-005, REQ-006]` 待验证目标：`dispatch_delivery_result` 仅在成功发送候选后登记 pending，发送失败回填原 ready 结果；`confirm_delivery` 串行提交，已提交同身份返回 `AlreadyCommitted`，未知或同 round 冲突身份返回 `Rejected`。
- [ ] `[REQ-013]` 待验证目标：`MAX_PENDING_DELIVERIES=32` 和 `start_dialog` admission 检查限定 pending；`ready_delivery` 的单个 Option 及 `publish_delivery_result`/发送失败回填路径应证明 ledger 之外最多一个 ready，证据为代码结构而非集成断言。
- [ ] `[REQ-014]` 待验证目标：`DeliveredHistory::commit` 以身份与 round 去重，按 `MainRound` 定位插入；快照复制有序 exchange，迟到确认不改变当前 generation。
- [ ] `[REQ-007, REQ-012]` 待验证目标：`ActorState::run` 分别处理两个外部通道关闭；结束时先 abort/drain、记账并构造摘要，再发送 shutdown 回复。生成任务没有保活外部请求通道的 sender。
- [ ] `[REQ-012, REQ-015]` 待验证目标：`DeliveryHandle` 的整个 receiver/sender 随 handle 释放；`close_delivery_boundary` 清理当前请求/用户文本、ready、waiter 和 pending、abort 当前任务，不修改已提交历史；`start_dialog` 在通道已关闭时直接拒绝输入。
- [ ] `[REQ-015]` 待验证目标：`DeliveryHandle::pending_candidate` 是单个 receiver Option；入队成功与保存之间没有新 await，恢复按可变引用等待，完成成功/错误/reply 关闭后清空。入队失败在保存前返回 `Closed`，一次等待取消不触发整个 handle 关闭契约。

## 回归敏感性

- [ ] `[REQ-009, REQ-015]` 待验证目标：隔离实验中上述 6 项 Delivery 单测在旧接收实现上 2 通过、4 失败，保留 receiver 后 6 通过，覆盖取消窗口而非只验证成功路径。
- [ ] `[REQ-004, REQ-009]` 待验证目标：删除完整身份 guard 的临时副本触发 `dialog_completions_require_every_current_identity_field` 断言失败，退出码 101。
- [ ] `[REQ-007, REQ-009]` 待验证目标：把 shutdown 回复移到 abort/drain 前的临时副本触发 `shutdown_reply_waits_for_pending_model_task_drain` 断言失败，退出码 101。

## 文档与入口

- [ ] `[REQ-008, REQ-009]` 待验证目标：`SessionActor::spawn` 的 1 项 doctest 应通过，覆盖提交、取候选、确认、关闭和等待任务的公共 API 用法。
- [ ] `[REQ-008]` 待验证目标：`src/main.rs` 和 `examples/text_dialog.rs` 运行验收均输出 `Echo: hello`。
- [ ] `[REQ-010]` 待验证目标：README 的 Status/Development 记录 Phase 0-1 当前能力、取消安全等待、独立 handle、32 项 pending、有序确认历史和运行命令，明确语音、工具、检索、持久化、电话及生产服务器未实现。
- [ ] `[REQ-010, REQ-015]` 待验证目标：`DeliveryHandle` 与 `next_candidate` 代码文档说明整个 handle 关闭及取消后恢复；当前 API 示例属于 Rust 文档与 example，不要求 Provider guide 维护当前 API 清单。
- [ ] `[REQ-010]` 待验证目标：`docs/spec.md` 承担稳定架构与不变量；开发、测试和 Provider 指南承担注入、边界所有权、确定性验证和适配原则，具体实现设计、数值、测试名称/数量与结果由本 change 记录。

## 仓库验证

- [ ] `[REQ-009, REQ-011]` 待验证目标：`cargo test --all-targets --all-features` 应通过，实际为 9 unit（6 delivery + 3 session）和 15 integration；doctest 单独验收，不混入 all-targets 数量。
- [ ] `[REQ-009, REQ-011]` 待验证目标：`cargo test --doc --all-features` 应通过，实际为 1 doctest。
- [ ] `[REQ-011]` 待验证目标：`cargo fmt --check` 与 `cargo clippy --all-targets --all-features -- -D warnings` 应通过。
- [ ] `[REQ-011]` 待验证目标：`.github/workflows/ci.yml` 在 pull request 和 main push 上显式运行格式、严格 Clippy、all-targets 测试及独立 doctest。
- [ ] `[REQ-009, REQ-010, REQ-011]` 待验证目标：`git diff --check` 应通过。

## 完成记录

- [ ] `[REQ-009, REQ-010, REQ-015]` 待验证目标：REQ-001 至 REQ-015 具备完整需求、Design、任务依赖和可追溯 checkpoint，身份与关闭先后均有独立验收证据。
- [ ] `[REQ-009, REQ-010, REQ-011]` 待验证目标：全部任务与 checkpoint 有对应实现及验收结果；行为要求与实际测试数量分别记录。
- [ ] `[REQ-009, REQ-010]` 待验证目标：文档无执行者机密标识、过程对话、本机绝对路径、凭据或临时实验文件；未声称具备 benchmark、fuzz、真实 Provider、ASR/TTS 或音频能力。

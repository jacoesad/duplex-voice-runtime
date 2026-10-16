# 验收清单

## 流程与职责证据

流程规则的最终内容证据为 `specs/README.md` 的 `Change IDs`、`Requirements and Traceability`、`Lifecycle`、`Amendments`、`Documentation Boundary`，以及 `docs/development.md` 的 `Specification-Driven Change Workflow`、`Branch, Commit, and Merge Request Workflow` 和 `Documentation Updates`。

- [ ] `[REQ-001]` 待验证目标：`specs/<change-id>/` 的发现、复用和命名规则已写入开发流程。
- [ ] `[REQ-001]` 待验证目标：当前 workflow `spec.md` 在标题后记录完整且与目录一致的元数据。
- [ ] `[REQ-001]` 待验证目标：核心章节与按适用性添加的可选章节已在 `specs/README.md` 定义，且不要求空章节。
- [ ] `[REQ-001]` 待验证目标：每个 requirement 均有 change 内唯一连续的 ID，批准后不重编号或复用。
- [ ] `[REQ-002]` 待验证目标：`proposed`、`approved`、`in-progress`、`completed` 和 `superseded` 的转换条件已写入长期规则。
- [ ] `[REQ-004]` 待验证目标：提案阶段只允许修改 `spec.md`、`tasks.md` 和 `checklist.md`。
- [ ] `[REQ-002, REQ-004]` 待验证目标：明确获得审批并更新为 `approved` 后才能开始代码或长期文档实施。
- [ ] `[REQ-005]` 待验证目标：明确实现任务由 subagent 执行，主 agent 负责审查和验收。
- [ ] `[REQ-005]` 待验证目标：无依赖任务允许并行，共享调用链或工作区的任务必须串行。
- [ ] `[REQ-007]` 待验证目标：`tasks.md` 的完成状态在实施过程中持续更新。
- [ ] `[REQ-007]` 待验证目标：每个 top-level task 引用至少一个有效 requirement ID。
- [ ] `[REQ-007]` 待验证目标：每个 checklist checkpoint 以有效 requirement ID 开头并指向对应代码、文档或测试证据。
- [ ] `[REQ-007]` 待验证目标：验收失败会生成新的修复任务，并在修复后重新验证。
- [ ] `[REQ-008]` 待验证目标：开发流程保留“契约 -> deterministic fake -> Actor 集成 -> 失败路径 -> 真实适配器”的顺序。
- [ ] `[REQ-006]` 待验证目标：提交按照核心类型、运行时行为、测试和文档等能力边界组织。
- [ ] `[REQ-006]` 待验证目标：提交标题说明目的；正文可选且不重复标题，常规验证由 MR/PR 和 CI 承载。
- [ ] `[REQ-006]` 待验证目标：未推送历史重写要求最终 tree 保持一致并重新运行验证。
- [ ] `[REQ-003]` 待验证目标：`docs/README.md#ownership-boundaries`、`specs/README.md#documentation-boundary` 与本 spec 明确架构原则、可复用方法、README 当前能力、代码文档实际 API 和 change 历史证据的职责，没有“所有当前实现事实均由 docs 描述”的冲突或大段重复。
- [ ] `[REQ-003, REQ-007]` 待验证目标：completed change 保留在 `specs/`，且未提前创建归档目录。
- [ ] `[REQ-001, REQ-003]` 待验证目标：文档没有内部仓库信息、本机绝对路径、凭据或私有资源引用。
- [ ] `[REQ-003, REQ-010]` 待验证目标：最终 Markdown 相对链接和章节引用有效，证据对应实际目标文件与章节。

## 仓库验证

- [ ] `[REQ-007]` 待验证目标：`cargo fmt --check` 通过。
- [ ] `[REQ-007]` 待验证目标：`cargo test --all-targets --all-features` 通过。
- [ ] `[REQ-007]` 待验证目标：工作流完成快照仅含 binary，尚无 library target；doctest 在此阶段不适用，library 引入后由对应功能 change 验收。
- [ ] `[REQ-007]` 待验证目标：`cargo clippy --all-targets --all-features -- -D warnings` 通过。
- [ ] `[REQ-007]` 待验证目标：功能分支、提交、验证结果和未执行的推送/MR操作已明确报告。

## Amendment 规则证据

- [ ] `[REQ-009]` 待验证目标：`specs/README.md` 和 `docs/development.md` 均将不改变 scope、observable behavior、acceptance 或 compatibility 的实现细节分流为只更新 `tasks.md`，并保持 `in-progress`。
- [ ] `[REQ-009]` 待验证目标：两份流程文档均要求 material amendment 暂停受影响实施、更新三份 change 文档、回到 `proposed`，并在重新审批后按 `approved` -> `in-progress` 继续。
- [ ] `[REQ-009]` 待验证目标：approved requirement 的纯澄清保留既有 ID；observable contract 改变时分配连续新 ID、不复用旧 ID 并记录 replacement。
- [ ] `[REQ-009]` 待验证目标：amendment 保留已完成任务并新增返工或迁移任务；证据失效的 checkpoint 会重新打开且只能用新证据关闭。
- [ ] `[REQ-009]` 待验证目标：completed change 不会因后续变化重新打开；后续工作创建新 change，旧 change 只在实际被替代时标记为 `superseded`。

## 指导与实现隔离证据

- [ ] `[REQ-003, REQ-010]` 待验证目标：`docs/spec.md` 的开篇、`Target repository layout` 和 `Provider interfaces` 将领域、布局与接口标为设计意图或草图，而非当前 API；`Engineering principles` 和 `Required invariants` 保留所有权、身份、阶段约束与有界结算。
- [ ] `[REQ-010]` 待验证目标：`docs/spec.md` 的 `One state owner per call`、`Bounded concurrency` 及相关 invariant 保留输入关闭后已接纳工作的完成、派发、结算，交付边界丢失后的停止策略，以及可恢复结果、显式回收和容量释放，不指定具体 receiver 或固定容量。
- [ ] `[REQ-010]` 待验证目标：`docs/testing.md#test-scopes` 按目的与适用条件组织测试；开发、测试和 Provider 适配指南保留 Rust、Tokio、目录与领域术语的方法示例，不含特定测试名称、数量、固定运行时容量或当前功能库存。
- [ ] `[REQ-010]` 待验证目标：`docs/testing.md#identity-and-generation-cases` 保留身份各维独立验证、成功与错误结果及匹配对照；`Delivery Settlement` 保留权威确认、幂等结算、逻辑顺序与容量释放。
- [ ] `[REQ-010]` 待验证目标：`docs/testing.md#cancellation-and-shutdown` 保留入队前、排队后、回复后的取消边界与恢复要求，并在必要清理完成前保持关闭响应 pending，不以任务结束后的状态替代排序证据。
- [ ] `[REQ-010]` 待验证目标：`docs/testing.md#regression-sensitivity` 要求在隔离副本验证断言敏感性；具体测试、数量、变异结果和命令证据由对应 change 记录，不复制回长期方法文档。
- [ ] `[REQ-003]` 待验证目标：`docs/README.md#ownership-boundaries` 与 `docs/development.md#documentation-updates` 将当前能力和运行入口交给 README，将实际 API 用法交给代码文档与示例。
- [ ] `[REQ-003, REQ-010]` 待验证目标：`specs/README.md#documentation-boundary` 将具体设计、数值 defaults、测试名称与数量及执行证据交给对应 change；长期指南不另建重复实现清单。
- [ ] `[REQ-001, REQ-007, REQ-010]` 待验证目标：本 change 元数据为 `completed`，`REQ-001` 至 `REQ-010` 唯一且连续；任务 7、任务 8 和本节 checkpoint 覆盖文档职责与隔离要求，所有 requirement 引用有效。

---
title: 价格参考与用量提醒
description: 区分当前 API 参考、历史估算和实际账单。
sidebar:
  order: 6
---

## 三种不同金额

| 金额 | 含义 |
| --- | --- |
| 来源报告金额 | 客户端报告的金额，其本身也可能是客户端估算；保留币种及依据。 |
| 历史估算 | 按观察时保存的价格快照计算，后续价格更新不改写历史。 |
| 当前 API 参考 | 使用当前已核验按量价进行对照，不等于订阅账单，也不证明计费渠道。 |

费用估算默认关闭。未知型号、渠道歧义、缺字段和不完整档位保留缺口，多币种不合并。
缓存读、缓存写、输入、输出和价格阈值遵循来源已经核验的语义。

缺少精确渠道价格时，可展示同一已核验型号的官方 API 参考，并明确标注。Provider ID 可以使用
自定义名称，搜索官方参考不需要 provider 别名映射。Copilot CLI 原生的 provider-name/model-id
选择形式只在查找价格时去掉一个前导命名空间，原始身份不变。先按价格快照优先级选择价目，
再检查渠道和币种歧义；已选价目内部的冲突仍未计价。型号系列相似不能作为依据。用户明确授权的
Kimi K2.8 Preview → K2.7 Code 参考标注为替代，不改变模型身份或历史金额。

## 内置 API 价格

展开**查看模型单价**，再展开**价格依据**。如果匹配到唯一且已核验的 API 型号，
面板会显示已知的上下文窗口、最大输出、默认输出上限、官方来源和核验日期。
这些参数描述的是参考 API。输入和输出共用上下文窗口，计价分档则按请求用量确定。

离线目录在查询 API 参考价时，将 [Kimi Code 的 `k3.2-flash`](https://www.kimi.com/code/docs/en/kimi-code/models.html)
对应到 [`kimi-k3.2-flash`](https://platform.kimi.com/docs/guide/kimi-k3-2-flash-quickstart)，
用量记录保留原名。上下文窗口和可设置的最大输出均为 1,048,576 个 token，
API 默认输出上限为 131,072 个 token。2026 年 12 月 30 日的官方定价指南列出了以下每百万
token 的单价，整个窗口采用同一费率。

| API | 未缓存输入 | 缓存命中 | 写入 5 分钟 | 写入 1 小时 | 输出 |
| --- | ---: | ---: | ---: | ---: | ---: |
| [中国区（人民币）](https://www.kimi.com/resources/kimi-k3-2-flash-pricing) | 2 | 0.04 | 2 | 4 | 8 |
| [全球（美元）](https://www.kimi.ai/resources/kimi-k3-2-flash-pricing) | 0.30 | 0.006 | 0.30 | 0.60 | 1.20 |

内置价格以 12 月 30 日为首次核实价格的日期。更早的用量可查看当前参考价，已保存的估算保持不变。
缓存有效期未知时，写入部分不计价。[StepAudio 3 Chat](https://platform.stepfun.ai/docs/en/announcements/stepaudio-3-release)
也收录了 12 月 18 日起的美元和[人民币单价](https://platform.stepfun.com/docs/zh/announcements/stepaudio-3-release)，
仅适用于按 token 计费的 Chat API。

2026 年 12 月 26 日的快照新增了
[Claude Opus 和 Sonnet 5.6](https://platform.claude.com/docs/en/about-claude/pricing)、
[Gemini Helium](https://aistudio.google.com/docs/pricing#gemini-helium)、
[Mistral 5 Nano 和 Flash](https://docs.mistral.ai/resources/release-notes/2026-12-17-mistral-5-nano-and-flash-public-preview/)
及 [GPT-6.2 Cyber](https://developers.openai.com/api/docs/models/gpt-6.2-cyber) 的标准美元费率。
GPT-6.2 Cyber 的输入量（含缓存读取）超过 272,000 个 token 时，整次请求按长上下文费率计价。

[SubQ Savant 1.5 的折扣](https://docs.subq.ai/using-the-api/models/)在 UTC 时间 12 月 28 日内结束。
快照在 12 月 21 日至 27 日采用[首发优惠价](https://subq.ai/subq-savant-1-5)，12 月 29 日起采用常规价。
快照只支持按 UTC 整日记录价格，因此 12 月 28 日不计价。

## 可选在线价格

价格刷新默认关闭。内置来源为 `models.dev/api.json`，请求不携带用量记录。
原始响应长缓存默认三天，可配置 1–365 天；下载或校验失败回退上一次成功缓存。
仅符合条件的官方按量条目入库，订阅占位不变成价格。

## 用量和费用提醒

用量和费用提醒默认关闭。选择本地日或月，以及已知 token 阈值或单币种历史估算阈值。
金额提醒需要开启估算。提醒只在应用内显示，不停止 Agent 或采集。

已知下界达到阈值时可以提醒；没有提醒不能证明完整用量未超设定阈值。界面说明用量或价格
部分覆盖。持久保存的用户/时区/周期/指标/币种/阈值身份防止重扫、重启后重复通知。

精确运算、归档范围、汇率参考、例外和质量规则见[价格规则](/zh-cn/reference/design/pricing/)、
[看板修正规则](/zh-cn/reference/design/dashboard-repair/)和
[用量和费用提醒规则](/zh-cn/reference/design/budget-reminders/)。

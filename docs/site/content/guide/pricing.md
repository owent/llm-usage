---
title: Price references and usage alerts
description: Distinguish current API references, historical estimates and real bills.
sidebar:
  order: 6
---

## Three different amounts

| Amount | Interpretation |
| --- | --- |
| Source-reported cost | The local client reports an amount; it may itself be a client estimate. Keep its currency and basis. |
| Historical estimate | Usage priced with a stored snapshot at observation time. Later price updates do not rewrite it. |
| Current API reference | A comparison using the current verified pay-as-you-go price, not your subscription bill or proof of your billing channel. |

Cost estimation is disabled by default. Unknown models, ambiguous channels, missing
fields and incomplete tiers remain visible gaps. Currencies are not merged. Cache read,
cache write, input, output and price thresholds use the source's verified semantics.

If an exact channel price is unavailable, the product can show a clearly identified
official API reference for the same verified model. Provider IDs may be custom names and need no
provider-alias mapping for this search. Copilot CLI's native provider-name/model-id selection loses one
leading namespace for price lookup only, while its raw identity stays unchanged. Snapshot priority selects
a tariff before channel/currency ambiguity is evaluated; conflicts within that selected tariff remain
unpriced. Model-series similarity
is not enough. The explicitly authorized Kimi K2.8 Preview to K2.7 Code reference is labeled as a
substitute; it does not change model identity or historical amounts.

## Bundled API prices

Expand **View model unit prices**, then **Price basis**. For a single verified API model,
the panel shows the context window, maximum output, documented default output limit,
source and verification date when available. The limits describe the reference API.
Input and output share the context window. A pricing threshold determines which rates
apply to a request, independently of the window size.

The offline catalogue recognizes [Kimi Code `k3.2-flash`](https://www.kimi.com/code/docs/en/kimi-code/models.html)
as [`kimi-k3.2-flash`](https://platform.kimi.ai/docs/guide/kimi-k3-2-flash-quickstart)
for API comparisons. Its context window and maximum output setting are both 1,048,576
tokens. The API defaults to a 131,072-token output limit. The original name stays in
usage records. The December 30, 2026 pricing guides document these flat rates per million
tokens across the entire window.

| API | Uncached input | Cache hit | 5-minute write | 1-hour write | Output |
| --- | ---: | ---: | ---: | ---: | ---: |
| [China (CNY)](https://www.kimi.com/resources/kimi-k3-2-flash-pricing) | 2 | 0.04 | 2 | 4 | 8 |
| [Global (USD)](https://www.kimi.ai/resources/kimi-k3-2-flash-pricing) | 0.30 | 0.006 | 0.30 | 0.60 | 1.20 |

The bundle uses December 30 as the first verified pricing date. Earlier usage can show
the current reference without changing saved estimates. Writes with unknown lifetimes
remain unpriced. [StepAudio 3 Chat](https://platform.stepfun.ai/docs/en/announcements/stepaudio-3-release)
also has USD and [CNY token rates](https://platform.stepfun.com/docs/zh/announcements/stepaudio-3-release)
from December 18. They apply only to the Chat API.

The December 26, 2026 snapshot adds standard USD rates for
[Claude Opus and Sonnet 5.6](https://platform.claude.com/docs/en/about-claude/pricing),
[Gemini Helium](https://aistudio.google.com/docs/pricing#gemini-helium),
[Mistral 5 Nano and Flash](https://docs.mistral.ai/resources/release-notes/2026-12-17-mistral-5-nano-and-flash-public-preview/)
and [GPT-6.2 Cyber](https://developers.openai.com/api/docs/models/gpt-6.2-cyber).
The last model switches the whole request to long-context rates above 272,000 input tokens,
including cached input.

The [SubQ Savant 1.5 discount](https://docs.subq.ai/using-the-api/models/) ends during
December 28 UTC. The snapshot uses the [launch rates](https://subq.ai/subq-savant-1-5)
for December 21–27 and regular rates from December 29. It leaves December 28 unpriced
because the snapshot stores whole UTC dates.

## Optional online prices

Price refresh is off by default. The built-in source is `models.dev/api.json`; the request
sends no local usage data. Raw responses have a long-lived cache (three days by default,
configurable from 1–365), and download/validation failure falls back to the last successful
cache. Only eligible official pay-as-you-go entries are imported; subscription placeholders
do not become prices.

## Usage and cost alerts

Usage and cost alerts are off by default. Choose a local day or month and a known-token threshold,
or a single-currency historical-estimate threshold. Monetary reminders require estimation
to be enabled. The reminder appears within the app and does not stop an agent or collection.

A known lower bound reaching the threshold can trigger a reminder. Not receiving a reminder
does not prove complete usage stayed below the configured threshold. The UI explains partial usage or price
coverage. A saved user/timezone/period/metric/currency/threshold identity prevents repeated
notifications after rescanning or restarting.

Exact arithmetic, archive scope, exchange references, exceptions and quality rules are in
the [pricing rules](/reference/design/pricing/), [dashboard repair specification](/reference/design/dashboard-repair/)
and [usage and cost alert rules](/reference/design/budget-reminders/).

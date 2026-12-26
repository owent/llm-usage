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
because the snapshot stores whole UTC dates. A catalogue entry alone does not supply
a price. For example, [Kimi K3.2 Flash](https://platform.kimi.com/docs/pricing/chat)
is listed for sales inquiries only.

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

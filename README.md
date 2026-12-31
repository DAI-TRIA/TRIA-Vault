# TRIA Vault

[English](#english) | [日本語](#日本語)

**[Download Kit 0.4 / 配布ZIPをダウンロード](https://github.com/DAI-TRIA/TRIA-Vault/raw/refs/heads/main/dist/TRIA-Vault-6N-Kit-0.4.zip)** · [SHA-256](https://github.com/DAI-TRIA/TRIA-Vault/blob/main/dist/SHA256SUMS)

Linux x86_64 · Rust CLI · MCP (Node.js 24) · [日本語の使い方](README.ja.md) · [English guide](README.en.md) · [AI guide](AGENT-GUIDE.md)

## English

**An external memory for your AI, controlled by you.**

You can tell your AI, in your own words:

- “Summarize this conversation and register it in my Vault.”
- “Record this decision.”
- “Remind me why we made that decision last time.”

You choose what to save. The AI organizes the records and, in later sessions, searches for relevant information and checks the original text. You don't have to explain everything again or memorize commands. The purpose of Vault is to let the LLM select the information it needs from the records you have chosen to keep.

### How to get started

Download the ZIP above and give it to an AI that has a workspace with file and program execution access. Ask:

> Read the README and set up TRIA Vault. Test the included demo first. Do not change my existing records.

Let the AI handle the setup where the necessary software and permissions are available. Merely attaching a ZIP to a chat without a suitable execution environment is not enough.

The intended integration is MCP for MUSE and scripts for GPT and Gemini. The kit includes an [AI operator guide](AGENT-GUIDE.md) so the AI can handle setup, testing and operation.

### Can I use it on my phone?

The developer reports that paid users with access to a supported AI work environment can use Vault from a smartphone, and that free MUSE users can use a compatible execution environment or MCP connection. File execution, persistent storage and the appropriate permissions are required. The Linux binary does not need to run natively on the phone. Compatibility with every plan or individual app has not been independently verified.

### Development status

Kit 0.4 implements 6N search, ranking, reading and registration into a new dedicated database. CLI and MCP registration, readback and rejection tests passed on isolated fictional data. Existing Vault 0.5 and demo databases are read-only from this kit. There is no automatic migration, synchronization, overwrite or deletion.

Vault stores records separately from the model's learned weights. Its 6N ranking uses ternary comparisons, term proximity and recording dates to help an AI locate relevant evidence, not to decide whether it is true. Explicit user instructions control recording; automatic capture is not the intended workflow. Personal databases, records and credentials will not be distributed.

Related research: [TRIA and the Vault/Harness precursor research](https://github.com/DAI-TRIA/TRIA-project).

## 日本語

**AIに「前回の続きを思い出して」と頼める外部記憶です。**

例えば、いつもどおりAIに話しかけます。

- 「この会話をここまでまとめてボルトに登録して」
- 「この決定を記録して」
- 「前に決めた理由を思い出して」

残す内容は利用者自身が決め、整理はAIに任せます。次の会話ではAIが関連する記録を探して、原文を確認します。毎回説明し直したり、操作コマンドを覚えたりする必要を減らすための仕組みです。記録の中から必要な情報を選別するのはLLM自身です。

### 導入方法

上の配布ZIPをダウンロードし、ファイルを扱い、プログラムを実行できるAIに渡してください。

> READMEを読んでTRIA Vaultを導入して。まずデモで確認して。既存の私の記録は変更しないで。

必要な環境と権限が揃っていれば、設定はAIに任せて構いません。実行環境のない通常のチャットにZIPを添付するだけでは導入できません。

MUSEではMCP、GPT・Geminiではスクリプトを使う構成を想定しています。キットには[AI向け取扱説明書](AGENT-GUIDE.md)を同梱し、導入・検証・運用をAIに任せられるようにしています。

### スマホでも使える？

開発者の運用経験では、対応するAIの作業環境を利用できる有料ユーザーならスマホからも使用でき、MUSEでは無料ユーザーでも対応する実行環境やMCP接続があれば利用できます。ファイル実行、永続保存、接続権限が必要です。スマホ本体でLinuxバイナリを直接動かすという意味ではありません。各サービス・プランすべてでの動作は独立検証していません。

### 開発状況

Kit 0.4では6N検索・順位付け・本文読み出しに加え、新規専用DBへの登録機能を実装しました。CLIとMCPで、架空データの登録・読み戻し・不正条件の拒否を隔離試験で確認済みです。既存Vault 0.5と同梱デモDBは本キットでは読み出し専用です。自動移行・同期・上書き・削除はできません。

記録はAIの学習済み重みとは別に保存します。6Nは三値比較、語の近さ、記録日を利用して関連情報の候補を探す仕組みで、真偽を決めるものではありません。利用者が明示した内容を記録する運用を目指しており、個人のDB・記録・認証情報は配布しません。

関連研究：[TRIA本体・Vault/Harnessの前提研究](https://github.com/DAI-TRIA/TRIA-project)。

## Development / 開発について

**DAI-TRIA**

This project is developed through full AI-assisted vibe coding, using GPT, Gemini and MUSE in parallel for design, implementation, experiments, independent checks and documentation. The author sets the research objectives and makes the final decisions. The author does not speak English; English text is translated and drafted by AI under the author's review.

本プロジェクトはGPT、Gemini、MUSEを並列活用したフルバイブコーディングで開発しています。設計・実装・実験・独立検証・文書作成にAIを全面活用し、研究の目的と最終判断は作者が決めています。作者は英語ができないため、英語文面は監修のうえAIに翻訳・作成を任せています。

## License / ライセンス

[Apache License 2.0](LICENSE). Original materials are licensed only to the extent the author has rights to grant; third-party materials retain their applicable terms.

作者が許諾権限を有する独自資料にApache-2.0を適用し、第三者資料は各自の条件に従います。

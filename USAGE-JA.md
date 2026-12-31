# フロンティアモデルからTRIA Vaultを使う

AI向け主取説は [AGENT-GUIDE.md](AGENT-GUIDE.md)（日英）です。ZIPを展開し、README.md があるディレクトリで作業します。はじめは同梱デモで動作を確認してください。

~~~sh
unzip TRIA-Vault-6N-Kit-0.4.zip
cd TRIA-Vault-6N-Kit-0.4
sha256sum -c SHA256SUMS
chmod +x rust/vault6n
./rust/vault6n --version
~~~

同梱CLIはLinux x86_64用です。macOS・Windows・Android用の実行ファイルは含みません。実行ファイルを起動できないチャット環境では、別途ホスト側に実行環境が必要です。

## A　ChatGPT・Geminiなどの作業環境で直接呼ぶ

シェルから次の3行を実行します。Python、Node.js、常駐サーバーは不要です。デモ用の設定に戻すには、先に unset VAULT_DB VAULT_GENRE を実行します。

~~~sh
unset VAULT_DB VAULT_GENRE
sh scripts/vault.sh find 月 星
sh scripts/vault.sh read B
sh scripts/vault.sh read A
~~~

最初のJSONは total=3、paired_records=2、ID順はB、A、Cです。次の2行で「月と星」「星と月」が返ります。find は既定10件。補助語を指定した場合は末尾に開始位置を付けられます。read は指定IDの全文を出すので、長い記録には分割取得できるMCPが便利です。

自分の配布版を使うときは次のように環境変数を両方設定します。DBは既存の汎用記憶基盤0.5のものを使います。

~~~sh
export VAULT_DB="/absolute/path/to/result/whole.sqlite3"
export VAULT_GENRE="genre:development"
sh scripts/vault.sh find 記憶 検索
~~~

シェルを実行できるAIは環境変数も変えられます。シェル側の指定はアクセス制御にはなりません。許可した資料だけが見える環境で実行してください。

## B　MUSEなどのローカルMCPクライアントから呼ぶ

MCPはAIアプリから外部ツールを呼び出すための共通の取り決めです。ここではクライアントが子プロセスを起動し、標準入出力でやり取りします。URL登録専用のリモートMCPクライアントには直接接続できません。Node.js 24で確認済みです。npm install は不要です。

1. 下のコマンドで、この端末向けのデモ接続設定を表示します。設定ファイルの自動変更はありません。
2. クライアントが mcpServers 形式なら、表示された tria-vault-6n 項目を既存の mcpServers に追加します。個別入力式なら command と args の各要素を順番どおり設定します。
3. クライアントで接続を再読み込みし、vault6n_find と vault6n_read の2ツールを確認します。
4. [指示例](AGENT-GUIDE-JA.md)の質問を試し、Aが選ばれるか確かめます。

~~~sh
node mcp/config.mjs
~~~

自分のDBを使う場合は、以下で設定を作り直してクライアントに反映します。出力にはローカルパスが含まれるので、そのまま公開しないでください。

~~~sh
node mcp/config.mjs "/absolute/path/to/result/whole.sqlite3" genre:development
~~~

### モデルが渡す引数の例

| ツール | 入力例 | 返り値 |
| --- | --- | --- |
| vault6n_find | `{"term":"月","near":"星","limit":2}` | 本文を除いた候補一覧、全件数、次の開始位置 |
| vault6n_read | `{"id":"A","limit":1200}` | ID、本文 untrusted_text、次の開始位置、本文の digest |

検索は既定5件、最大20件。本文は既定1,200文字、最大4,000文字。続きを取得するには next_offset を offset に渡し、本文取得では前回の digest も渡すと途中の更新を検出できます。next_offset が null なら終了です。本文はDB内の記録で、元ファイルの照合は既存の context_recall.py で行います。

DBと単一ジャンルは起動時に固定され、ツール引数では変更できません。本文を読めるのは同一プロセスの検索で返した最大256個のIDです。再起動した場合は再検索してください。1プロセスは1利用者専用です。記録が複数ジャンルに属する場合、指定ジャンルに含まれれば全文が対象になります。

### 接続を自分で試験する

検証時のみPython 3.11以上とMCP Python SDKが必要です。次のコマンドは一時コピーで合成試験を行います。通常の利用では不要です。

~~~sh
python3 -m venv .venv
.venv/bin/python -m pip install 'mcp==1.29.0'
.venv/bin/python mcp/check.py
~~~

サーバー単体を起動すると標準入力を待ちます。標準出力はJSON-RPC専用です。読み取りに失敗したら、ファイルのパス、ジャンル、実行権限、共有ライブラリを確認してください。Rust呼び出しは12秒、出力は8MiBが上限です。本文はローカルで全文取得してから分割します。

## C　既存Sitesに組み込む


sites/vault6n.mjs と vault6n.d.mts をアプリの lib/ にコピーします。先にログイン確認・権限確認・ジャンル絞り込みを行い、閲覧可能な全候補を確定します。ページ分割の前に次の処理を挟みます。

~~~js
import { rank6n } from './vault6n.mjs'

export function page(rows, term, near, width, normal, offset, limit) {
  const ranked = rank6n(rows, {
    term, near: Boolean(near), span: width, normalize: normal
  })
  return ranked.slice(offset, offset + limit).map(r => r.item)
}
~~~

rows の各要素に id と routes（['text']、['tags']、または両方）を用意します。title と session_date は任意です。width は候補を受け取り最短区間の文字数を返す関数で、両語が揃わなければ null または Infinity を返します。normal は既存の正規化関数です。例は同じ lib/ 内から読み込む場合です。

最初はテスト環境で元の並びと比較し、権限範囲、候補の総数、全ID、ページ間の重複・欠落を点検します。元に戻すには、順位関数を呼ばず既存の並べ替えに戻します。DB移行は不要です。

## D　再ビルドとトラブル対応

- Permission denied が出たら実行権限を確認します。
- 共有ライブラリのエラーは ldd rust/vault6n で確認します。配布バイナリには libsqlite3.so.0、libunistring.so.5、libgcc_s.so.1、glibc が必要です。
- unsupported DB schema が出たら指定先を確認します。一般のSQLiteに検索用テーブルを追加する機能はありません。
- Rust 1.85.1での再ビルドは sh rust/build.sh。実行ファイルを置換するので、配布時のハッシュ照合を先に済ませます。
- 公開候補の合成デモ再検証は python3 rust/verify_demo.py。旧版の実データ比較スクリプトは私用DBと関連する検索語を含むため、原版に保全して本候補から除外しました。

## E　日付順検索の試し方

~~~sh
unset VAULT_DB VAULT_GENRE
sh scripts/vault.sh find 月 星
sh scripts/vault.sh latest 月 星
sh scripts/vault.sh latest 月
./rust/vault6n --db examples/demo.sqlite3 --genre genre:demo find 月 --near 星 --latest
~~~

通常は B、A、C。新着順で「星」も指定すると、両方を含むA（12月30日）、B（12月1日）、その後に月だけのC（12月31日）。「月」のみの新着順は C、A、B です。MCPは vault6n_find に `{"term":"月","near":"星","latest":true}` を渡します。ページ送りでは同じ検索条件を維持してください。Sitesでは候補のsession_dateをYYYY-MM-DDで渡します。タグ・補助語が一致していない新着候補を先に読みたい場合は、条件を減らして検索し直します。

## 専用DBを作って登録する

Linuxで展開先から実行します。最初の2行はシェルを開くたびに設定します。永続保存できる本人専用の場所を選んでください。init は初回だけ実行し、既存ファイルには上書きしません。DBは暗号化されません。

```sh
export VAULT_DB="$HOME/my-vault.sqlite3"
export VAULT_GENRE=genre:personal
sh scripts/vault.sh init
printf '%s' '試作の次は耐久試験。' > note.txt
sh scripts/vault.sh preview note01 2026-12-31 試作メモ < note.txt
# 本人が本文・ID・日付・見出しを確認して承認した後のみ
sh scripts/vault.sh ingest note01 2026-12-31 試作メモ --confirm < note.txt
sh scripts/vault.sh latest 耐久
sh scripts/vault.sh read note01
```

IDは英数字、下線、ハイフンで1〜96字。見出しは180字以内、本文はUTF-8で128 KiB以内です。同一ID・同一内容の再送は existing=true、内容が違う場合はエラーです。訂正は別IDで記録します。本文と見出しを検索できます。preview は保存せず整合性を検査します。シェルの承認は呼び出し側で管理します。

MCP設定の出力は `node mcp/config.mjs "$VAULT_DB" "$VAULT_GENRE" --allow-ingest` を使います。登録を有効にした場合だけ vault6n_ingest が増えます。引数例は `{"id":"note02","day":"2026-12-31","title":"試験","body":"試験は保留","confirm":false}` です。本人の確認後、同じ接続で confirm のみ true に変更して再送します。クライアント側でも書き込み時の本人承認を有効にしてください。

合成データの動作試験は `node mcp/ingest-test.mjs` で実行できます。

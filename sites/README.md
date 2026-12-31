# TRIA Vault 6N Sites 0.3.0

A dependency-free ES module for ranking pre-filtered search results. No storage, network, authentication, or telemetry. Run `node test.mjs` to check the ranking and the Rust reference digest.

Sites向けの検索順位モジュールです。JavaScript本体、TypeScript型宣言、合成試験だけで動作します。個人のボルト、DB、認証情報、保存処理、通信処理は同梱しません。単体でサイトや検索DBを構築する機能はありません。

## 最小例

~~~js
import {rank6n} from './vault6n.mjs'
const rows = [
  {id:'a',title:'星の記録',routes:['text'],span_chars:8},
  {id:'b',title:'月の記録',routes:['text'],span_chars:8}
]
const ranked = rank6n(rows,{term:'月',near:true})
console.log(ranked.map(r=>r.item.id)) // ['b','a']
~~~

## 既存Sitesへの差し込み例

lib/ に vault6n.mjs と vault6n.d.mts を置きます。TypeScriptの例です。既存の認証・権限・ジャンル・本文・タグの選別後、ページ切り出し前に限って適用します。許可されていない候補を渡さないでください。結果全体の順位を変えるので、ページ間で同じ版と同じ設定を使います。

~~~ts
import {rank6n, type Candidate} from './vault6n.mjs'
// 既存の近接測定と正規化関数を利用。enabled は呼び出し側が設定。
function order<T extends Candidate>(all: T[], term: string,
    normal: (s:string)=>string, width?: (x:T)=>number) {
  return rank6n(all,{term,near:!!width,span:width,normalize:normal})
    .map(r=>r.item)
}
~~~

reader.ts の候補型が Dict[] なら、id と routes を検証してから Candidate 型に絞ります。近接検索時は readScores 後に order(all,term,normal,width) を呼び、その配列を slice してから従来どおり抜粋を付けます。通常検索では width を省略します。元の並びを残したいときはランカーを通しません。実サイトの変更・デプロイは含みません。

## 判定と限界

- 本文とタグの両方、本文のみ、タグのみの順を維持。各区分内は最短区間の文字数が第一優先。欠測は末尾。同順位なら6Nスコア、見出し一致、ID順。入力配列を変更しません。
- raw は本文ヒット、近接語共起、タグヒット、指定日以降、80文字以内の共起、見出し一致の順。since は任意の YYYY-MM-DD。指定なし、日付不明は中立。単体の正規化はNFKC＋小文字化です。ホストと合わせる場合は normalize を渡します。
- 正八面体の6頂点・12辺、対頂点 0–5、1–3、2–4。N6の係数を [0,0,0,1] に固定し、隣接値の対を符号和で合流、元入力を再注入して2回同期更新。state は計算後の信号で観測事実ではありません。score はrawとstateの合計。飽和や同点があり、点数は信頼確率ではありません。
- Node 24.24.0で test.mjs 合格。Rust版0.1の net() で0から728を下位桁から三進展開し各桁から1を引いた入力を評価。6出力をカンマ区切り、末尾LFで連結したSHA-256と一致。全729状態での回路一致を検査し、検索品質は未評価です。
- 手元のSites版 measure 関数と合成120件を組み合わせた別試験では候補集合と経路・近接幅の優先順を維持し、56件が同順位内で移動。元のアプリのビルド・実運用・D1接続は未試験。

[Apache License 2.0](../LICENSE)

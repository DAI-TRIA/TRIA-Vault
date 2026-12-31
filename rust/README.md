# TRIA Vault 6N RS 0.4

汎用記憶基盤 0.5 のSQLiteを直接読む検索CLI試作。既存の配布版を展開したディレクトリに移動して使います。パスは配置に合わせて変更してください。DB・原文・検索ログは同梱しません。

~~~sh
# From the kit root
./rust/vault6n --db examples/demo.sqlite3 --genre genre:demo find 月 --near 星
./rust/vault6n --db examples/demo.sqlite3 --genre genre:demo find 月 --baseline
./rust/vault6n --db examples/demo.sqlite3 --genre genre:demo find 月 --near 星 --latest
./rust/vault6n --db examples/demo.sqlite3 --genre genre:demo show A
~~~

## 境界

- 対象環境は Linux x86_64、glibc、libsqlite3.so.0、libunistring.so.5、libgcc_s.so.1。外部Rust crateは0。標準ライブラリのほかOSの共有ライブラリを使います。db.rs のFFIにunsafeあり。自分の信頼できるDBでのみ試してください。
- --genre は1指定。全対象は --all-genres を明示。--nature は任意。find は本文に対するNFKC＋casefold後の部分一致。SQLiteの読み取り専用接続、変数バインドを使用。--tag は1個の分類を別候補経路として追加。未登録キーに対するエラー処理やUnicode版はPython版と異なる場合があります。
- --baseline は本文とタグの両方、本文だけ、タグだけの順で、各区分内はID順。通常は各区分内で近接窓の短い順、6Nを含む点数の高い順、題名一致、ID順。--near がなくても動作。span は両語を含む最短区間を正規化後のUnicode文字数で示す。近接語なし・不一致はnull。--since は日付の優先条件で、絞り込みではありません。
- show は記録のDB格納本文に表示用の改行を加えて出力。前後関係と原文の整合確認は従来どおり context_recall.py --id ID --genre genre:KEY を使用。既存0.5 DBへの原資料ヘッダ検索、複数タグ群、登録、移行、監査は従来CLIを継続。共有Vaultの追加記録に接続する機能はありません。
- 全件走査と候補ソートを実施。メモリは候補数に応じ増加。順位は参考であり真偽を決定しません。

## 6Nの実験条件

6頂点のrawは順に本文一致、近接語の共起、指定タグ、指定日以降、80文字以内の共起、見出し一致。−1は近接語なしや指定日より古いこと、0は情報なし等、+1は支持。共起と日付は指定時だけ評価。6番目は見出し一致を初期値とし、採用判断には全頂点の合計を使用。
正八面体の対頂点は0–5、1–3、2–4。12辺を双方向に使い、各頂点で隣接4信号を2組ずつ合流してから元の入力を再注入。同期2回後がnet。TRIA Compute RSのN6定義を参照し、各合流は係数[0,0,0,1]の符号和。各頂点で複数回評価します。score はrawとnetの総和。netは伝播信号であり観測事実はrawに限る。符号和は飽和しやすく、80文字・2回は試験値。学習や意味推論は行いません。

## ビルド・検証

~~~sh
sh build.sh
python3 verify_demo.py
sha256sum -c SHA256SUMS
~~~

SHA256SUMSは配布時のファイル用。再ビルド前に照合してください。Pythonは公開用の合成デモ試験だけに必要です。既存私用DBとの比較試験は原版に保全し、公開候補には収録していません。

- rustc 1.85.1、Linux x86_64。strip・LTO後371,120バイト。単体5試験で正八面体の相互接続・全729入力の値域・近接窓・Unicode・日付を確認。
- 公開候補では個人記録に結び付く元の実データ比較・具体的な検索語・件数・時間を除外し、元報告を非公開原本に保全しました。
- 同梱の架空3記録による独立再試験では、通常順B/A/C、新着順（補助語あり）A/B/C、補助語なしC/A/B、A本文「星と月」とDBのSHA-256不変を確認します。
- 6N固有の検索精度改善、一般的なベクトル検索との優劣は未証明です。

0.4 の init / preview / ingest はキット独自の単一ジャンルDB用です。使用例は ../USAGE-JA.md を参照。Rust直接実行では ingest が確定操作です。承認の取得は呼び出し側の責任です。

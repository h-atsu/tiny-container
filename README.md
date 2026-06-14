# tiny-container

`lizrice/containers-from-scratch` のチュートリアルを参考に、Rust で小さな
コンテナランタイムを実装してみるためのリポジトリです。

現時点では「コンテナっぽさ」を少しずつ組み立てている途中で、実用的な
コンテナランタイムではありません。Linux namespace や cgroup の仕組みを
Rust から触って理解するための学習用コードです。

## いま実装していること

- `run` サブコマンドで子プロセスを起動する
- 子プロセス起動前に UTS namespace を分離する
- `child` サブコマンド側で hostname を `container` に変更する
- 標準入力、標準出力、標準エラーを親プロセスから引き継ぐ
- 実行したコマンドの終了ステータスを呼び出し元へ返す

## まだ TBD なこと

- PID namespace の分離
- mount namespace の分離
- root filesystem / `chroot` / `pivot_root`
- `/proc` の mount
- cgroup によるリソース制御
- network namespace
- user namespace
- capability の調整
- 後片付けやエラーハンドリングの整理

## 必要なもの

- Linux
- Rust toolchain
- namespace を操作できる権限

UTS namespace の作成や hostname の変更には環境によって root 権限または
適切な capability が必要です。権限が足りない場合は `Operation not permitted`
のようなエラーになります。

## 使い方

ビルドします。

```sh
cargo build
```

任意のコマンドを小さなコンテナ環境の中で起動します。

```sh
sudo cargo run -- run /bin/sh
```

起動した shell の中で hostname を確認すると、`container` に変わっていることが
分かります。

```sh
hostname
```

外側の環境に戻るには shell を終了します。

```sh
exit
```

## コマンド

```text
tiny-container run <command> [args...]
tiny-container child <command> [args...]
```

通常は `run` を使います。`child` は `run` から内部的に呼び出される
サブコマンドです。

## 元になったチュートリアル

- [lizrice/containers-from-scratch](https://github.com/lizrice/containers-from-scratch)

Go で書かれている元チュートリアルの流れを追いながら、Rust の
`std::process::Command` と `nix` crate を使って書き直しています。

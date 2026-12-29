# sat-descarga-masiva

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/sat-descarga-masiva?style=social&logo=rust)](https://crates.io/crates/sat-descarga-masiva)
[![crates.io downloads](https://img.shields.io/crates/d/sat-descarga-masiva?style=social&logo=rust)](https://crates.io/crates/sat-descarga-masiva)
[![docs.rs](https://img.shields.io/docsrs/sat-descarga-masiva?style=social&logo=docsdotrs)](https://docs.rs/sat-descarga-masiva)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/sat-descarga-masiva/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/sat-descarga-masiva/actions/workflows/ci.yml)

メキシコの税務当局 SAT の Web サービス (バージョン 1.5) のクライアントです。請求書 (CFDI) と源泉徴収証明書を一括ダウンロードできます。

サービス自体に合わせて、API とそのドキュメントはスペイン語です。

## 使い方

```sh
cargo add sat-descarga-masiva --features cliente
```

```rust,no_run
use sat_descarga_masiva::{Cliente, Consulta, Fiel, Servicio};
use std::fs;

async fn download() -> Result<(), Box<dyn std::error::Error>> {
    let fiel = Fiel::new(&fs::read("efirma.cer")?, &fs::read("efirma.key")?, "password")?;
    let mut client = Cliente::new(Servicio::cfdi(), fiel)?;

    let (start, end) = ("2026-01-01T00:00:00".parse()?, "2026-01-31T23:59:59".parse()?);
    let id = client.solicitar(&Consulta::recibidos(start, end)).await?;

    // Minutes or hours later:
    let progress = client.verificar(&id).await?;
    for package in progress.paquetes() {
        fs::write(format!("{package}.zip"), client.descargar(package).await?)?;
    }
    Ok(())
}
```

[`descargar`](../examples/descargar.rs) のサンプルは、待機も含めて一連の処理全体を実行します。

## 提供する機能

- **サービスの 4 つのステップ**: 認証、リクエスト、検証、ダウンロードに対応します。請求書と源泉徴収証明書の両方が対象です。
- **バージョン 1.5 のすべての検索条件**: 発行分、受領分、または税務フォリオ番号による指定、XML またはメタデータ、状態、種類、補足 (complemento)、取引相手を指定できます。
- **送信前に SAT のルールを検査します。** そのため、リクエストが無駄になりません。
- **純粋な Rust による e.firma の署名**を行い、OpenSSL は不要です。`.cer` と `.key` のファイルを直接読み込み、e.firma と電子印鑑 (sello digital) を区別します。
- **任意の HTTP クライアント**を使えます。`cliente` フィーチャーを有効にしない場合、このクレートはリクエストの組み立てとレスポンスの読み取りだけを行い、送信は利用者が行います。

## 使う前に

- **1 件のリクエストには**数分から数時間、場合によっては数日かかります。確認は数分おきに行ってください。
- **すべてのリクエストの識別子を保存してください。** SAT は処理中のものと同一のリクエストを拒否し、同じ条件の XML リクエストは 2 回までしか許可しません。
- **パッケージは取得でき次第保存してください。** パッケージは 72 時間で期限切れになり、それぞれ 2 回までダウンロードできます。
- **e.firma は厳重に管理してください。** e.firma は自筆の署名と同等です。リポジトリにコミットしたり、共有したりしないでください。

## テスト方法

SAT にはテスト環境がないため、自動テストでは架空の e.firma と、SAT のレスポンスを模倣するローカルサーバーを使います。署名は公開鍵で検証し、その正規化形式は `xmllint` で確認しました。メッセージの構造は、コミュニティで参照実装とされている [phpcfdi/sat-ws-descarga-masiva](https://github.com/phpcfdi/sat-ws-descarga-masiva) のものと同じです。

バージョン 1.0.0 は、本番のサービスに対してはテストしていません。本番で何か失敗した場合は issue を作成してください。その際、e.firma や送信したメッセージは含めないでください。

## フィーチャー

| フィーチャー | 追加されるもの |
|---|---|
| `cliente` | `Cliente`。[`reqwest`](https://crates.io/crates/reqwest) を使ってリクエストを送信します |

## サポートする最小の Rust バージョン

Rust 1.88 です。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/sat-descarga-masiva/discussions) をご利用ください。

## ライセンス

[sat-descarga-masiva](https://github.com/fernandodilland/sat-descarga-masiva) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

このプロジェクトは Servicio de Administración Tributaria とは提携していません。

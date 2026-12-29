# sat-descarga-masiva

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/sat-descarga-masiva?style=social&logo=rust)](https://crates.io/crates/sat-descarga-masiva)
[![crates.io downloads](https://img.shields.io/crates/d/sat-descarga-masiva?style=social&logo=rust)](https://crates.io/crates/sat-descarga-masiva)
[![docs.rs](https://img.shields.io/docsrs/sat-descarga-masiva?style=social&logo=docsdotrs)](https://docs.rs/sat-descarga-masiva)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/sat-descarga-masiva/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/sat-descarga-masiva/actions/workflows/ci.yml)

墨西哥税务机关 SAT 的 web service 1.5 版客户端，用于批量下载发票（CFDI）和预扣税凭证。

和该服务本身一样，API 及其文档使用西班牙语。

## 用法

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

[`descargar`](../examples/descargar.rs) 示例演示了完整流程，包括中间的等待。

## 它提供什么

- **服务的四个步骤**：身份认证、请求、查验和下载，适用于发票和预扣税凭证。
- **1.5 版的全部查询条件**：开具的、收到的或按税务编号（folio fiscal）查询；XML 或元数据；状态、类型、补充项（complemento）和交易对方。
- **发送前先检查 SAT 的规则**，避免浪费任何请求。
- **纯 Rust 实现的 e.firma 签名**，无需 OpenSSL。它直接读取 `.cer` 和 `.key` 文件，并能区分 e.firma 与数字印章。
- **任意 HTTP 客户端**。不启用 `cliente` feature 时，本 crate 只构建请求和读取响应，由你自己发送。

## 使用之前

- **一个请求需要**几分钟到几小时，有时要几天。请每隔几分钟查验一次。
- **保存每个请求的标识符**。SAT 会拒绝与正在处理中的请求完全相同的请求，并且相同条件的 XML 请求只允许两次。
- **拿到包后立即保存**。它们在 72 小时后过期，每个包可以下载两次。
- **妥善保管 e.firma**。它等同于你的手写签名。不要把它提交到代码仓库，也不要分享给他人。

## 它是如何测试的

SAT 没有测试环境，因此自动化测试使用一个虚构的 e.firma 和一个模仿其响应的本地服务器。签名用公钥验证，其规范化形式已用 `xmllint` 核对。报文结构与社区的参考实现 [phpcfdi/sat-ws-descarga-masiva](https://github.com/phpcfdi/sat-ws-descarga-masiva) 的报文结构相同。

1.0.0 版尚未在线上服务上测试过。如果在线上出现问题，请提交 issue，但不要附上你的 e.firma 或发送过的报文。

## Features

| Feature | 添加的内容 |
|---|---|
| `cliente` | `Cliente`，它使用 [`reqwest`](https://crates.io/crates/reqwest) 发送请求 |

## 最低支持的 Rust 版本

Rust 1.88。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/sat-descarga-masiva/discussions) 提问。

## 许可证

[sat-descarga-masiva](https://github.com/fernandodilland/sat-descarga-masiva) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。

本项目与 Servicio de Administración Tributaria 没有任何关联。

# sat-descarga-masiva

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/sat-descarga-masiva?style=social&logo=rust)](https://crates.io/crates/sat-descarga-masiva)
[![crates.io downloads](https://img.shields.io/crates/d/sat-descarga-masiva?style=social&logo=rust)](https://crates.io/crates/sat-descarga-masiva)
[![docs.rs](https://img.shields.io/docsrs/sat-descarga-masiva?style=social&logo=docsdotrs)](https://docs.rs/sat-descarga-masiva)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/sat-descarga-masiva/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/sat-descarga-masiva/actions/workflows/ci.yml)

Client for version 1.5 of the web service of the SAT, the Mexican tax authority,
for downloading invoices (CFDI) and withholding certificates in bulk.

The API and its documentation are in Spanish, like the service itself.

## Usage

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

The [`descargar`](examples/descargar.rs) example goes through the whole process,
including the wait.

## What it offers

- **The four steps of the service**: authentication, request, verification and
  download, for invoices and for withholding certificates.
- **All the criteria of version 1.5**: issued, received or by fiscal folio; XML or
  metadata; status, type, complement and counterparties.
- **The rules of the SAT checked before sending**, so that no request is wasted.
- **Signatures with the e.firma in pure Rust**, without OpenSSL. It reads the
  `.cer` and `.key` files directly, and tells the e.firma from the digital seal.
- **Any HTTP client.** Without the `cliente` feature, the crate only builds the
  requests and reads the responses, and you send them.

## Before you use it

- **A request takes** from minutes to hours, and sometimes days. Check it every
  several minutes.
- **Keep the identifier of every request.** The SAT rejects a request identical to
  one in progress, and allows only two XML requests with the same criteria.
- **Save the packages as soon as you get them.** They expire after 72 hours, and
  each can be downloaded twice.
- **Take care of the e.firma.** It is equivalent to your handwritten signature.
  Do not commit it to a repository or share it.

## How it is tested

The SAT has no test environment, so the automated tests use a fictitious e.firma
and a local server that imitates its responses. The signatures are verified with
the public key, and their canonical form was checked with `xmllint`. The messages
have the same structure as those of
[phpcfdi/sat-ws-descarga-masiva](https://github.com/phpcfdi/sat-ws-descarga-masiva),
the reference of the community.

Version 1.0.0 has not been tested against the live service. If something fails
there, open an issue, without your e.firma or the message that was sent.

## Features

| Feature | Adds |
|---|---|
| `cliente` | `Cliente`, which sends the requests with [`reqwest`](https://crates.io/crates/reqwest) |

## Minimum supported Rust version

Rust 1.88.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/sat-descarga-masiva/discussions) for questions.

## License

[sat-descarga-masiva](https://github.com/fernandodilland/sat-descarga-masiva) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

This project is not affiliated with the Servicio de Administración Tributaria.

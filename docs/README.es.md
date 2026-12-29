# sat-descarga-masiva

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/sat-descarga-masiva?style=social&logo=rust)](https://crates.io/crates/sat-descarga-masiva)
[![crates.io downloads](https://img.shields.io/crates/d/sat-descarga-masiva?style=social&logo=rust)](https://crates.io/crates/sat-descarga-masiva)
[![docs.rs](https://img.shields.io/docsrs/sat-descarga-masiva?style=social&logo=docsdotrs)](https://docs.rs/sat-descarga-masiva)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/sat-descarga-masiva/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/sat-descarga-masiva/actions/workflows/ci.yml)

Cliente para la versión 1.5 del servicio web del SAT, la autoridad fiscal de
México, para la descarga masiva de facturas (CFDI) y de constancias de
retenciones.

La API y su documentación están en español, igual que el servicio.

## Uso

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

El ejemplo [`descargar`](../examples/descargar.rs) hace el recorrido completo,
incluida la espera.

## Qué ofrece

- **Los cuatro pasos del servicio**: autenticación, solicitud, verificación y
  descarga, para facturas y para constancias de retenciones.
- **Todos los criterios de la versión 1.5**: emitidos, recibidos o por folio
  fiscal; XML o metadatos; estado, tipo, complemento y contrapartes.
- **Las reglas del SAT revisadas antes de enviar**, para no desperdiciar
  solicitudes.
- **Firma con la e.firma en Rust puro**, sin OpenSSL. Lee directamente los
  archivos `.cer` y `.key`, y distingue la e.firma del sello digital.
- **Cualquier cliente HTTP.** Sin la opción `cliente`, la biblioteca solo arma las
  peticiones y lee las respuestas, y tú las envías.

## Antes de usarlo

- **Una solicitud tarda** de minutos a horas, y a veces días. Verifícala cada
  varios minutos.
- **Guarda el identificador de cada solicitud.** El SAT rechaza una solicitud
  idéntica a otra en curso, y solo permite dos solicitudes de XML con los mismos
  criterios.
- **Guarda los paquetes en cuanto los recibas.** Caducan a las 72 horas, y cada
  uno se puede descargar dos veces.
- **Cuida la e.firma.** Equivale a tu firma autógrafa. No la subas a un
  repositorio ni la compartas.

## Cómo se prueba

El SAT no tiene un ambiente de pruebas, así que las pruebas automáticas usan una
e.firma ficticia y un servidor local que imita sus respuestas. Las firmas se
verifican con la llave pública, y su forma canónica se comprobó con `xmllint`. Los
mensajes tienen la misma estructura que los de
[phpcfdi/sat-ws-descarga-masiva](https://github.com/phpcfdi/sat-ws-descarga-masiva),
la referencia de la comunidad.

La versión 1.0.0 no se ha probado contra el servicio real. Si algo falla ahí, abre
un reporte, sin incluir tu e.firma ni el mensaje enviado.

## Opciones

| Opción | Agrega |
|---|---|
| `cliente` | `Cliente`, que envía las peticiones con [`reqwest`](https://crates.io/crates/reqwest) |

## Versión mínima de Rust

Rust 1.88.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero
lee [CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/sat-descarga-masiva/discussions) para las preguntas.

## Licencia

[sat-descarga-masiva](https://github.com/fernandodilland/sat-descarga-masiva) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

Este proyecto no tiene relación con el Servicio de Administración Tributaria.

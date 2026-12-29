//! Cliente del servicio web de descarga masiva de CFDI y retenciones del SAT,
//! versión 1.5.
//!
//! El SAT entrega las facturas de un contribuyente en cuatro pasos: autenticarse
//! con la e.firma, solicitar los documentos de un periodo, verificar hasta que
//! la solicitud esté lista y descargar los paquetes, que son archivos ZIP.
//!
//! Esta biblioteca arma y firma las peticiones y lee las respuestas, sin elegir
//! por ti cómo enviarlas:
//!
//! ```no_run
//! use sat_descarga_masiva::{Consulta, Fiel, Servicio, respuesta};
//! use std::{fs, time::SystemTime};
//! # fn enviar(_: &sat_descarga_masiva::Peticion) -> String { String::new() }
//!
//! let fiel = Fiel::new(&fs::read("efirma.cer")?, &fs::read("efirma.key")?, "contraseña")?;
//! let servicio = Servicio::cfdi();
//!
//! // `enviar` hace el POST con el cliente HTTP que prefieras.
//! let peticion = servicio.autenticar(&fiel, SystemTime::now())?;
//! let token = respuesta::token(&enviar(&peticion))?;
//!
//! let consulta = Consulta::recibidos("2026-01-01T00:00:00".parse()?, "2026-01-31T23:59:59".parse()?);
//! let peticion = servicio.solicitar(&fiel, &token, &consulta)?;
//! let id = respuesta::solicitud(&enviar(&peticion))?;
//!
//! let peticion = servicio.verificar(&fiel, &token, &id)?;
//! let avance = respuesta::verificacion(&enviar(&peticion))?;
//! for paquete in avance.paquetes() {
//!     let peticion = servicio.descargar(&fiel, &token, paquete)?;
//!     fs::write(format!("{paquete}.zip"), respuesta::paquete(&enviar(&peticion))?)?;
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Con la opción `cliente`, `Cliente` también las envía y renueva la sesión.
//!
//! # Lo que conviene saber del servicio
//!
//! - Una solicitud tarda de minutos a horas, y a veces días. Verifica cada
//!   varios minutos, no cada segundo.
//! - Los paquetes caducan a las 72 horas y cada uno se puede descargar dos veces.
//!   Guárdalos en cuanto los recibas.
//! - El SAT rechaza una solicitud idéntica a otra vigente, y limita las de XML a
//!   dos por los mismos criterios. Guarda el identificador de cada solicitud.
//! - Las fechas de la consulta son hora del centro de México.
//!
//! # Seguridad
//!
//! La e.firma equivale a una firma autógrafa. La llave privada se descifra solo
//! en memoria, nunca sale del programa y no aparece al imprimir [`Fiel`]. Las
//! firmas usan RSA con SHA-1 porque es lo único que acepta el servicio.
//!
//! # Opciones
//!
//! - `cliente`: `Cliente`, que envía las peticiones con `reqwest`.
#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(feature = "cliente")]
mod cliente;
mod consulta;
mod error;
mod fecha;
mod fiel;
mod firma;
pub mod respuesta;
mod servicio;

#[cfg(feature = "cliente")]
pub use cliente::Cliente;
pub use consulta::{Consulta, Contenido, Estado, TipoComprobante};
pub use error::{ConsultaInvalida, Error, ErrorFiel, FechaInvalida};
pub use fecha::FechaHora;
pub use fiel::Fiel;
pub use respuesta::{CodigoSolicitud, EstadoSolicitud, Token, Verificacion};
pub use servicio::{Peticion, Servicio};

#[cfg(all(doctest, feature = "cliente"))]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

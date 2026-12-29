//! Lectura de las respuestas del SAT.
//!
//! Cada función recibe el cuerpo de la respuesta HTTP. Los errores de SOAP llegan
//! con estado 500, así que conviene leer el cuerpo también en ese caso.
use crate::{Error, FechaHora};
use base64::{Engine as _, prelude::BASE64_STANDARD};
use roxmltree::{Document, Node};
use std::{
    fmt,
    time::{Duration, SystemTime},
};

/// Una sesión abierta.
#[derive(Clone, PartialEq, Eq)]
pub struct Token {
    valor: String,
    vence: SystemTime,
}

impl Token {
    /// Indica si todavía sirve, con un margen de 30 segundos para usarlo.
    #[must_use]
    pub fn es_vigente(&self, ahora: SystemTime) -> bool {
        ahora + Duration::from_secs(30) < self.vence
    }

    pub(crate) fn autorizacion(&self) -> String {
        format!("WRAP access_token=\"{}\"", self.valor)
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Token")
            .field("vence", &self.vence)
            .finish_non_exhaustive()
    }
}

/// En qué va una solicitud.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EstadoSolicitud {
    /// Aceptada (1).
    Aceptada,
    /// En proceso (2).
    EnProceso,
    /// Terminada (3): los paquetes están listos.
    Terminada,
    /// Error (4).
    Error,
    /// Rechazada (5). El motivo está en [`Verificacion::codigo`].
    Rechazada,
    /// Vencida (6): pasaron 72 horas desde que se generaron los paquetes.
    Vencida,
    /// Una clave que no está en la documentación.
    Otro(u32),
}

impl EstadoSolicitud {
    /// Indica si todavía hay que esperar.
    #[must_use]
    pub fn esta_pendiente(self) -> bool {
        matches!(self, Self::Aceptada | Self::EnProceso)
    }
}

/// El resultado de una solicitud.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CodigoSolicitud {
    /// Recibida con éxito (5000).
    Aceptada,
    /// Se agotaron las solicitudes con los mismos criterios (5002).
    Agotada,
    /// Hay demasiados documentos; pide un periodo más corto (5003).
    TopeMaximo,
    /// No hay documentos con esos criterios (5004).
    SinInformacion,
    /// Ya existe una solicitud vigente con los mismos criterios (5005).
    Duplicada,
    /// Una clave que no está en la documentación.
    Otro(u32),
}

/// El avance de una solicitud.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verificacion {
    estado: EstadoSolicitud,
    codigo: CodigoSolicitud,
    mensaje: String,
    documentos: u64,
    paquetes: Vec<String>,
}

impl Verificacion {
    /// En qué va.
    #[must_use]
    pub fn estado(&self) -> EstadoSolicitud {
        self.estado
    }

    /// El resultado, que explica por qué se rechazó.
    #[must_use]
    pub fn codigo(&self) -> CodigoSolicitud {
        self.codigo
    }

    /// El mensaje del SAT.
    #[must_use]
    pub fn mensaje(&self) -> &str {
        &self.mensaje
    }

    /// Cuántos documentos se encontraron.
    #[must_use]
    pub fn documentos(&self) -> u64 {
        self.documentos
    }

    /// Los identificadores de los paquetes por descargar.
    #[must_use]
    pub fn paquetes(&self) -> &[String] {
        &self.paquetes
    }
}

/// Lee la respuesta de [`Servicio::autenticar`](crate::Servicio::autenticar).
///
/// # Errors
///
/// Si el SAT no abrió la sesión o la respuesta no se entiende.
pub fn token(xml: &str) -> Result<Token, Error> {
    let documento = abrir(xml)?;
    let valor = buscar(
        &documento,
        &["Body", "AutenticaResponse", "AutenticaResult"],
    )?;
    let valor = valor.text().unwrap_or_default().trim();
    // Irá dentro de un encabezado HTTP, entre comillas.
    if valor.is_empty() || !valor.bytes().all(|b| b.is_ascii_graphic() && b != b'"') {
        return Err(Error::Respuesta(
            "el token está vacío o no es válido".into(),
        ));
    }
    let vence = buscar(&documento, &["Header", "Security", "Timestamp", "Expires"])?;
    let vence = vence
        .text()
        .and_then(|texto| texto.trim().get(..19)?.parse::<FechaHora>().ok());
    let vence = vence.and_then(FechaHora::como_utc);
    let vence = vence.ok_or(Error::Respuesta(
        "la fecha de vencimiento no es válida".into(),
    ))?;
    Ok(Token {
        valor: valor.to_owned(),
        vence,
    })
}

/// Lee la respuesta de [`Servicio::solicitar`](crate::Servicio::solicitar) y
/// devuelve el identificador de la solicitud.
///
/// # Errors
///
/// Si el SAT rechazó la solicitud o la respuesta no se entiende.
pub fn solicitud(xml: &str) -> Result<String, Error> {
    let documento = abrir(xml)?;
    let respuesta = buscar(&documento, &["Body"])?.first_element_child();
    let resultado = respuesta.and_then(|r| r.first_element_child());
    let resultado = resultado.ok_or(Error::Respuesta("el mensaje está vacío".into()))?;
    aceptada(resultado)?;
    match atributo(resultado, "IdSolicitud") {
        Some(id) if !id.is_empty() => Ok(id.to_owned()),
        _ => Err(Error::Respuesta(
            "falta el identificador de la solicitud".into(),
        )),
    }
}

/// Lee la respuesta de [`Servicio::verificar`](crate::Servicio::verificar).
///
/// Una solicitud rechazada no es un error de lectura: revisa
/// [`Verificacion::estado`].
///
/// # Errors
///
/// Si el SAT rechazó la petición o la respuesta no se entiende.
pub fn verificacion(xml: &str) -> Result<Verificacion, Error> {
    let documento = abrir(xml)?;
    let camino = [
        "Body",
        "VerificaSolicitudDescargaResponse",
        "VerificaSolicitudDescargaResult",
    ];
    let resultado = buscar(&documento, &camino)?;
    let mensaje = aceptada(resultado)?;
    let estado = match numero(resultado, "EstadoSolicitud")? {
        1 => EstadoSolicitud::Aceptada,
        2 => EstadoSolicitud::EnProceso,
        3 => EstadoSolicitud::Terminada,
        4 => EstadoSolicitud::Error,
        5 => EstadoSolicitud::Rechazada,
        6 => EstadoSolicitud::Vencida,
        otro => EstadoSolicitud::Otro(otro),
    };
    // Falta mientras la solicitud está en espera.
    let codigo = match numero(resultado, "CodigoEstadoSolicitud").unwrap_or(5000) {
        5000 => CodigoSolicitud::Aceptada,
        5002 => CodigoSolicitud::Agotada,
        5003 => CodigoSolicitud::TopeMaximo,
        5004 => CodigoSolicitud::SinInformacion,
        5005 => CodigoSolicitud::Duplicada,
        otro => CodigoSolicitud::Otro(otro),
    };
    let documentos = atributo(resultado, "NumeroCFDIs").and_then(|n| n.trim().parse().ok());
    let paquetes = hijos(resultado, "IdsPaquetes").filter_map(|nodo| nodo.text());
    let paquetes = paquetes
        .map(|id| id.trim().to_owned())
        .filter(|id| !id.is_empty());
    Ok(Verificacion {
        estado,
        codigo,
        mensaje,
        documentos: documentos.unwrap_or(0),
        paquetes: paquetes.collect(),
    })
}

/// Lee la respuesta de [`Servicio::descargar`](crate::Servicio::descargar) y
/// devuelve el contenido del archivo ZIP.
///
/// # Errors
///
/// Si el SAT rechazó la descarga o la respuesta no se entiende.
pub fn paquete(xml: &str) -> Result<Vec<u8>, Error> {
    let documento = abrir(xml)?;
    aceptada(buscar(&documento, &["Header", "respuesta"])?)?;
    let camino = ["Body", "RespuestaDescargaMasivaTercerosSalida", "Paquete"];
    let texto = buscar(&documento, &camino)?.text().unwrap_or_default();
    let texto: String = texto.split_ascii_whitespace().collect();
    match BASE64_STANDARD.decode(texto) {
        Ok(zip) if !zip.is_empty() => Ok(zip),
        _ => Err(Error::Respuesta("el paquete está vacío o dañado".into())),
    }
}

/// Abre el XML y busca primero si es un error de SOAP.
fn abrir(xml: &str) -> Result<Document<'_>, Error> {
    let documento = Document::parse(xml.trim_start_matches('\u{feff}').trim_start())
        .map_err(|e| Error::Respuesta(format!("no es XML: {e}")))?;
    if let Ok(falla) = buscar(&documento, &["Body", "Fault"]) {
        let texto = |nombre| {
            let nodo = hijos(falla, nombre).next();
            nodo.and_then(|n| n.text())
                .unwrap_or_default()
                .trim()
                .to_owned()
        };
        return Err(Error::Falla {
            codigo: texto("faultcode"),
            mensaje: texto("faultstring"),
        });
    }
    Ok(documento)
}

/// Los hijos con ese nombre. El SAT no es constante con las mayúsculas.
fn hijos<'a, 'i>(nodo: Node<'a, 'i>, nombre: &str) -> impl Iterator<Item = Node<'a, 'i>> {
    nodo.children()
        .filter(move |n| n.is_element() && n.tag_name().name().eq_ignore_ascii_case(nombre))
}

fn buscar<'a, 'i>(documento: &'a Document<'i>, camino: &[&str]) -> Result<Node<'a, 'i>, Error> {
    camino
        .iter()
        .try_fold(documento.root_element(), |nodo, nombre| {
            let falta = || Error::Respuesta(format!("falta el elemento {nombre}"));
            hijos(nodo, nombre).next().ok_or_else(falta)
        })
}

fn atributo<'a>(nodo: Node<'a, '_>, nombre: &str) -> Option<&'a str> {
    nodo.attributes()
        .find(|a| a.name().eq_ignore_ascii_case(nombre))
        .map(|a| a.value())
}

fn numero(nodo: Node<'_, '_>, nombre: &str) -> Result<u32, Error> {
    let valor = atributo(nodo, nombre).and_then(|valor| valor.trim().parse().ok());
    valor.ok_or_else(|| Error::Respuesta(format!("falta el atributo {nombre}")))
}

/// Revisa que el SAT haya aceptado la petición y devuelve su mensaje.
fn aceptada(nodo: Node<'_, '_>) -> Result<String, Error> {
    let mensaje = atributo(nodo, "Mensaje").unwrap_or_default().to_owned();
    match numero(nodo, "CodEstatus")? {
        5000 => Ok(mensaje),
        codigo => Err(Error::Rechazo { codigo, mensaje }),
    }
}

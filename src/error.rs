use std::fmt;

/// Por qué falló una operación.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// La consulta no cumple las reglas del servicio.
    Consulta(ConsultaInvalida),
    /// El SAT rechazó la petición.
    Rechazo {
        /// La clave, como 300 (usuario no válido) o 5002 (solicitudes agotadas).
        codigo: u32,
        /// La explicación del SAT.
        mensaje: String,
    },
    /// El servicio respondió con un error de SOAP.
    Falla {
        /// La clave del error.
        codigo: String,
        /// La explicación.
        mensaje: String,
    },
    /// La respuesta no tiene la forma esperada.
    Respuesta(String),
    /// El servidor respondió con un estado HTTP distinto de 200.
    Http(u16),
    /// No se pudo enviar la petición o recibir la respuesta.
    Transporte(Box<dyn std::error::Error + Send + Sync>),
    /// No se pudo firmar.
    Firma,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Consulta(_) => f.write_str("la consulta no es válida"),
            Self::Rechazo { codigo, mensaje } => write!(f, "el SAT respondió {codigo}: {mensaje}"),
            Self::Falla { codigo, mensaje } => {
                write!(f, "el servicio del SAT falló ({codigo}): {mensaje}")
            }
            Self::Respuesta(motivo) => write!(f, "respuesta inesperada del SAT: {motivo}"),
            Self::Http(estado) => write!(f, "el servidor del SAT respondió HTTP {estado}"),
            Self::Transporte(_) => f.write_str("no se pudo comunicar con el SAT"),
            Self::Firma => f.write_str("no se pudo firmar la petición"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Consulta(origen) => Some(origen),
            Self::Transporte(origen) => Some(origen.as_ref()),
            _ => None,
        }
    }
}

impl From<ConsultaInvalida> for Error {
    fn from(origen: ConsultaInvalida) -> Self {
        Self::Consulta(origen)
    }
}

/// Por qué el SAT rechazaría una consulta.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConsultaInvalida {
    /// El inicio no es anterior al fin.
    Periodo,
    /// No es un RFC.
    Rfc(String),
    /// No es un folio fiscal (UUID).
    Folio(String),
    /// Se indicaron demasiadas contrapartes: una como máximo en los recibidos y
    /// cinco en los emitidos.
    DemasiadasContrapartes,
    /// Los XML recibidos solo se pueden pedir si están vigentes. Para conocer
    /// los cancelados, pide los metadatos.
    XmlRecibidosCancelados,
}

impl fmt::Display for ConsultaInvalida {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Periodo => f.write_str("el inicio del periodo debe ser anterior al fin"),
            Self::Rfc(rfc) => write!(f, "{rfc:?} no es un RFC"),
            Self::Folio(folio) => write!(f, "{folio:?} no es un folio fiscal"),
            Self::DemasiadasContrapartes => f.write_str(
                "se admite un RFC emisor en los recibidos y cinco receptores en los emitidos",
            ),
            Self::XmlRecibidosCancelados => {
                f.write_str("los XML recibidos solo se pueden pedir si están vigentes")
            }
        }
    }
}

impl std::error::Error for ConsultaInvalida {}

/// Por qué no se pudo abrir la e.firma.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorFiel {
    /// El archivo `.cer` no es un certificado con llave RSA.
    Certificado,
    /// El certificado no contiene un RFC.
    SinRfc,
    /// Es un certificado de sello digital (CSD), que no sirve para la descarga.
    EsSello,
    /// La contraseña es incorrecta o el archivo `.key` está dañado.
    Llave,
    /// La llave privada no corresponde al certificado.
    NoCorresponden,
}

impl fmt::Display for ErrorFiel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Certificado => "el archivo .cer no es un certificado válido",
            Self::SinRfc => "el certificado no contiene un RFC",
            Self::EsSello => "es un certificado de sello digital y se necesita la e.firma",
            Self::Llave => "la contraseña es incorrecta o el archivo .key no es válido",
            Self::NoCorresponden => "la llave privada no corresponde al certificado",
        })
    }
}

impl std::error::Error for ErrorFiel {}

/// La fecha no existe o no está escrita como `2026-12-31T23:59:59`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FechaInvalida(pub(crate) ());

impl fmt::Display for FechaInvalida {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("la fecha debe existir y escribirse como 2026-12-31T23:59:59")
    }
}

impl std::error::Error for FechaInvalida {}

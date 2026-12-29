use crate::{Consulta, Error, Fiel, Token, firma};
use std::{fmt, time::SystemTime};

/// Una petición HTTP `POST` lista para enviarse.
#[derive(Clone, PartialEq, Eq)]
pub struct Peticion {
    url: String,
    soap_action: String,
    autorizacion: Option<String>,
    cuerpo: String,
}

impl Peticion {
    /// La dirección a la que se envía.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// El mensaje SOAP.
    #[must_use]
    pub fn cuerpo(&self) -> &str {
        &self.cuerpo
    }

    /// Los encabezados que hay que incluir.
    pub fn encabezados(&self) -> impl Iterator<Item = (&'static str, &str)> {
        [
            Some(("Content-Type", "text/xml; charset=utf-8")),
            Some(("SOAPAction", self.soap_action.as_str())),
            self.autorizacion
                .as_deref()
                .map(|valor| ("Authorization", valor)),
        ]
        .into_iter()
        .flatten()
    }
}

impl fmt::Debug for Peticion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // El cuerpo y la autorización permiten actuar en nombre del titular.
        f.debug_struct("Peticion")
            .field("url", &self.url)
            .field("soap_action", &self.soap_action)
            .finish_non_exhaustive()
    }
}

/// Uno de los servicios de descarga masiva. Arma las peticiones de cada paso.
///
/// Las respuestas se leen con las funciones de [`respuesta`](crate::respuesta).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Servicio {
    solicitudes: String,
    paquetes: String,
}

impl Servicio {
    /// El de facturas y demás comprobantes (CFDI).
    #[must_use]
    pub fn cfdi() -> Self {
        Self::personalizado(
            "https://cfdidescargamasivasolicitud.clouda.sat.gob.mx",
            "https://cfdidescargamasiva.clouda.sat.gob.mx",
        )
    }

    /// El de retenciones e información de pagos.
    #[must_use]
    pub fn retenciones() -> Self {
        Self::personalizado(
            "https://retendescargamasivasolicitud.clouda.sat.gob.mx",
            "https://retendescargamasiva.clouda.sat.gob.mx",
        )
    }

    /// Un servicio en otras direcciones, como un simulador para pruebas.
    ///
    /// La primera atiende la autenticación, las solicitudes y su verificación. La
    /// segunda, la descarga de paquetes. Se escriben sin diagonal al final.
    #[must_use]
    pub fn personalizado(solicitudes: impl Into<String>, paquetes: impl Into<String>) -> Self {
        Self {
            solicitudes: solicitudes.into(),
            paquetes: paquetes.into(),
        }
    }

    /// Abre una sesión. El token que devuelve el SAT dura cinco minutos.
    ///
    /// El reloj del equipo debe estar en hora.
    ///
    /// # Errors
    ///
    /// Si no se puede firmar.
    pub fn autenticar(&self, fiel: &Fiel, ahora: SystemTime) -> Result<Peticion, Error> {
        Ok(Peticion {
            url: format!("{}/Autenticacion/Autenticacion.svc", self.solicitudes),
            soap_action: "http://DescargaMasivaTerceros.gob.mx/IAutenticacion/Autentica".into(),
            autorizacion: None,
            cuerpo: firma::autenticacion(fiel, ahora)?,
        })
    }

    /// Solicita documentos.
    ///
    /// # Errors
    ///
    /// Si la consulta no cumple las reglas del servicio o no se puede firmar.
    pub fn solicitar(
        &self,
        fiel: &Fiel,
        token: &Token,
        consulta: &Consulta,
    ) -> Result<Peticion, Error> {
        let consulta = consulta.preparar(fiel.rfc())?;
        Ok(Peticion {
            url: format!("{}/SolicitaDescargaService.svc", self.solicitudes),
            soap_action: accion("ISolicitaDescargaService", consulta.operacion),
            autorizacion: Some(token.autorizacion()),
            cuerpo: firma::solicitud(fiel, &consulta)?,
        })
    }

    /// Pregunta cómo va una solicitud.
    ///
    /// # Errors
    ///
    /// Si no se puede firmar.
    pub fn verificar(&self, fiel: &Fiel, token: &Token, id: &str) -> Result<Peticion, Error> {
        let atributos = [
            ("IdSolicitud", id.to_owned()),
            ("RfcSolicitante", fiel.rfc().to_owned()),
        ];
        let operacion = "VerificaSolicitudDescarga";
        Ok(Peticion {
            url: format!("{}/VerificaSolicitudDescargaService.svc", self.solicitudes),
            soap_action: accion("IVerificaSolicitudDescargaService", operacion),
            autorizacion: Some(token.autorizacion()),
            cuerpo: firma::mensaje(fiel, operacion, "solicitud", &atributos, "")?,
        })
    }

    /// Descarga un paquete.
    ///
    /// # Errors
    ///
    /// Si no se puede firmar.
    pub fn descargar(&self, fiel: &Fiel, token: &Token, paquete: &str) -> Result<Peticion, Error> {
        let atributos = [
            ("IdPaquete", paquete.to_owned()),
            ("RfcSolicitante", fiel.rfc().to_owned()),
        ];
        let operacion = "PeticionDescargaMasivaTercerosEntrada";
        Ok(Peticion {
            url: format!("{}/DescargaMasivaService.svc", self.paquetes),
            soap_action: accion("IDescargaMasivaTercerosService", "Descargar"),
            autorizacion: Some(token.autorizacion()),
            cuerpo: firma::mensaje(fiel, operacion, "peticionDescarga", &atributos, "")?,
        })
    }
}

fn accion(contrato: &str, operacion: &str) -> String {
    format!("http://DescargaMasivaTerceros.sat.gob.mx/{contrato}/{operacion}")
}

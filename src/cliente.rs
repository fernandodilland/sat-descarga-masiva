use crate::{Consulta, Error, Fiel, Peticion, Servicio, Token, Verificacion, respuesta};
use reqwest::{Client, redirect::Policy};
use std::{
    fmt,
    time::{Duration, SystemTime},
};

/// Envía las peticiones al SAT y renueva la sesión cuando hace falta.
///
/// ```no_run
/// use sat_descarga_masiva::{Cliente, Consulta, Fiel, Servicio};
/// use std::fs;
///
/// # async fn ejemplo() -> Result<(), Box<dyn std::error::Error>> {
/// let fiel = Fiel::new(&fs::read("efirma.cer")?, &fs::read("efirma.key")?, "contraseña")?;
/// let mut cliente = Cliente::new(Servicio::cfdi(), fiel)?;
///
/// let enero = Consulta::emitidos("2026-01-01T00:00:00".parse()?, "2026-01-31T23:59:59".parse()?);
/// let id = cliente.solicitar(&enero).await?;
///
/// // Minutos u horas después:
/// for paquete in cliente.verificar(&id).await?.paquetes() {
///     fs::write(format!("{paquete}.zip"), cliente.descargar(paquete).await?)?;
/// }
/// # Ok(())
/// # }
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "cliente")))]
pub struct Cliente {
    http: Client,
    servicio: Servicio,
    fiel: Fiel,
    token: Option<Token>,
}

impl Cliente {
    /// Prepara un cliente. No se conecta hasta la primera operación.
    ///
    /// # Errors
    ///
    /// Si el sistema no permite preparar las conexiones seguras.
    pub fn new(servicio: Servicio, fiel: Fiel) -> Result<Self, Error> {
        let http = Client::builder()
            .connect_timeout(Duration::from_secs(30))
            .read_timeout(Duration::from_secs(120))
            // La sesión no debe llegar a otro servidor.
            .redirect(Policy::none())
            .build()
            .map_err(transporte)?;
        Ok(Self {
            http,
            servicio,
            fiel,
            token: None,
        })
    }

    /// Solicita documentos y devuelve el identificador de la solicitud.
    ///
    /// # Errors
    ///
    /// Si la consulta no es válida, el SAT la rechaza o falla la conexión.
    pub async fn solicitar(&mut self, consulta: &Consulta) -> Result<String, Error> {
        let token = self.sesion().await?;
        let peticion = self.servicio.solicitar(&self.fiel, &token, consulta)?;
        self.enviar(&peticion, respuesta::solicitud).await
    }

    /// Pregunta cómo va una solicitud.
    ///
    /// # Errors
    ///
    /// Si el SAT rechaza la petición o falla la conexión.
    pub async fn verificar(&mut self, solicitud: &str) -> Result<Verificacion, Error> {
        let token = self.sesion().await?;
        let peticion = self.servicio.verificar(&self.fiel, &token, solicitud)?;
        self.enviar(&peticion, respuesta::verificacion).await
    }

    /// Descarga un paquete y devuelve el contenido del archivo ZIP.
    ///
    /// El SAT solo permite descargar cada paquete dos veces.
    ///
    /// # Errors
    ///
    /// Si el SAT rechaza la petición o falla la conexión.
    pub async fn descargar(&mut self, paquete: &str) -> Result<Vec<u8>, Error> {
        let token = self.sesion().await?;
        let peticion = self.servicio.descargar(&self.fiel, &token, paquete)?;
        self.enviar(&peticion, respuesta::paquete).await
    }

    /// La sesión actual, o una nueva si está por vencer.
    async fn sesion(&mut self) -> Result<Token, Error> {
        let ahora = SystemTime::now();
        if let Some(token) = self.token.as_ref().filter(|t| t.es_vigente(ahora)) {
            return Ok(token.clone());
        }
        let peticion = self.servicio.autenticar(&self.fiel, ahora)?;
        let token = self.enviar(&peticion, respuesta::token).await?;
        self.token = Some(token.clone());
        Ok(token)
    }

    async fn enviar<T>(
        &self,
        peticion: &Peticion,
        leer: fn(&str) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let mut envio = self
            .http
            .post(peticion.url())
            .body(peticion.cuerpo().to_owned());
        for (nombre, valor) in peticion.encabezados() {
            envio = envio.header(nombre, valor);
        }
        let respuesta = envio.send().await.map_err(transporte)?;
        let estado = respuesta.status();
        let cuerpo = respuesta.text().await.map_err(transporte)?;
        match leer(&cuerpo) {
            // Los errores de SOAP llegan con estado 500 y son más claros.
            Err(falla @ Error::Falla { .. }) => Err(falla),
            _ if !estado.is_success() => Err(Error::Http(estado.as_u16())),
            resultado => resultado,
        }
    }
}

impl fmt::Debug for Cliente {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cliente")
            .field("servicio", &self.servicio)
            .field("fiel", &self.fiel)
            .field("token", &self.token)
            .finish_non_exhaustive()
    }
}

fn transporte(error: reqwest::Error) -> Error {
    Error::Transporte(error.into())
}

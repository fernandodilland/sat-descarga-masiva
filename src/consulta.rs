use crate::{ConsultaInvalida, FechaHora, fiel::es_rfc};

/// Qué se descarga de cada documento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Contenido {
    /// Los datos principales, en un archivo de texto. Incluye los cancelados.
    Metadatos,
    /// Los documentos completos.
    Xml,
}

/// La situación de los documentos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Estado {
    /// Vigentes y cancelados.
    Todos,
    /// Solo los vigentes.
    Vigente,
    /// Solo los cancelados.
    Cancelado,
}

/// La clase de comprobante.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TipoComprobante {
    /// Factura o recibo (I).
    Ingreso,
    /// Nota de crédito (E).
    Egreso,
    /// Traslado de mercancías (T).
    Traslado,
    /// Nómina (N).
    Nomina,
    /// Complemento de pago (P).
    Pago,
}

/// Qué documentos se quieren descargar.
///
/// Las reglas del servicio se revisan al armar la petición, con
/// [`Servicio::solicitar`](crate::Servicio::solicitar).
///
/// ```
/// use sat_descarga_masiva::{Consulta, Contenido, TipoComprobante};
///
/// let enero = Consulta::emitidos("2026-01-01T00:00:00".parse()?, "2026-01-31T23:59:59".parse()?)
///     .contenido(Contenido::Xml)
///     .tipo_comprobante(TipoComprobante::Ingreso)
///     .contraparte("XAXX010101000");
/// # Ok::<(), sat_descarga_masiva::FechaInvalida>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "hay que pasarla a `Servicio::solicitar`"]
pub struct Consulta(Clase);

#[derive(Debug, Clone, PartialEq, Eq)]
enum Clase {
    Folio(String),
    Periodo(Periodo),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Periodo {
    emitidos: bool,
    inicio: FechaHora,
    fin: FechaHora,
    contenido: Contenido,
    estado: Option<Estado>,
    tipo: Option<TipoComprobante>,
    complemento: Option<String>,
    contrapartes: Vec<String>,
    a_cuenta_de: Option<String>,
}

impl Consulta {
    /// Los documentos que emitió el titular de la e.firma en un periodo.
    pub fn emitidos(inicio: FechaHora, fin: FechaHora) -> Self {
        Self::periodo(true, inicio, fin)
    }

    /// Los documentos que recibió el titular de la e.firma en un periodo.
    pub fn recibidos(inicio: FechaHora, fin: FechaHora) -> Self {
        Self::periodo(false, inicio, fin)
    }

    /// Un solo documento, por su folio fiscal (UUID). No admite más criterios:
    /// si se indican, no tienen efecto.
    pub fn folio(folio: impl Into<String>) -> Self {
        Self(Clase::Folio(folio.into()))
    }

    fn periodo(emitidos: bool, inicio: FechaHora, fin: FechaHora) -> Self {
        Self(Clase::Periodo(Periodo {
            emitidos,
            inicio,
            fin,
            contenido: Contenido::Metadatos,
            estado: None,
            tipo: None,
            complemento: None,
            contrapartes: Vec::new(),
            a_cuenta_de: None,
        }))
    }

    fn cambiar(mut self, cambio: impl FnOnce(&mut Periodo)) -> Self {
        if let Clase::Periodo(periodo) = &mut self.0 {
            cambio(periodo);
        }
        self
    }

    /// Qué se descarga. Si no se indica, los metadatos.
    pub fn contenido(self, contenido: Contenido) -> Self {
        self.cambiar(|p| p.contenido = contenido)
    }

    /// La situación de los documentos. Si no se indica, todos; o los vigentes si
    /// se piden XML recibidos, que son los únicos que entrega el SAT.
    pub fn estado(self, estado: Estado) -> Self {
        self.cambiar(|p| p.estado = Some(estado))
    }

    /// Solo una clase de comprobante.
    pub fn tipo_comprobante(self, tipo: TipoComprobante) -> Self {
        self.cambiar(|p| p.tipo = Some(tipo))
    }

    /// Solo los que incluyen un complemento, con la clave del catálogo del SAT,
    /// como `nomina12`, `pagos20` o `cartaporte20`.
    pub fn complemento(self, clave: impl Into<String>) -> Self {
        self.cambiar(|p| p.complemento = Some(clave.into()))
    }

    /// Solo los de un RFC: el receptor en los emitidos o el emisor en los
    /// recibidos. En los emitidos se puede llamar hasta cinco veces.
    pub fn contraparte(self, rfc: impl Into<String>) -> Self {
        self.cambiar(|p| p.contrapartes.push(rfc.into().to_uppercase()))
    }

    /// Solo los emitidos a cuenta de un tercero.
    pub fn a_cuenta_de(self, rfc: impl Into<String>) -> Self {
        self.cambiar(|p| p.a_cuenta_de = Some(rfc.into().to_uppercase()))
    }

    /// Revisa las reglas y separa la consulta en el nombre de la operación, sus
    /// atributos en orden alfabético, como los exige la firma, y los receptores.
    pub(crate) fn preparar(&self, rfc: &str) -> Result<Preparada, ConsultaInvalida> {
        let p = match &self.0 {
            Clase::Folio(folio) => {
                if !es_folio(folio) {
                    return Err(ConsultaInvalida::Folio(folio.clone()));
                }
                let atributos = vec![("Folio", folio.clone()), ("RfcSolicitante", rfc.to_owned())];
                return Ok(Preparada {
                    operacion: "SolicitaDescargaFolio",
                    atributos,
                    receptores: Vec::new(),
                });
            }
            Clase::Periodo(periodo) => periodo,
        };
        let estado = p.revisar()?;
        let (emisor, receptor, receptores) = if p.emitidos {
            (Some(rfc.to_owned()), None, p.contrapartes.clone())
        } else {
            (
                p.contrapartes.first().cloned(),
                Some(rfc.to_owned()),
                Vec::new(),
            )
        };
        let tipo = p.tipo.map(|tipo| match tipo {
            TipoComprobante::Ingreso => "I",
            TipoComprobante::Egreso => "E",
            TipoComprobante::Traslado => "T",
            TipoComprobante::Nomina => "N",
            TipoComprobante::Pago => "P",
        });
        let estado = match estado {
            Estado::Todos => "Todos",
            Estado::Vigente => "Vigente",
            Estado::Cancelado => "Cancelado",
        };
        let contenido = match p.contenido {
            Contenido::Metadatos => "Metadata",
            Contenido::Xml => "CFDI",
        };
        let atributos = [
            ("Complemento", p.complemento.clone()),
            ("EstadoComprobante", Some(estado.to_owned())),
            ("FechaFinal", Some(p.fin.to_string())),
            ("FechaInicial", Some(p.inicio.to_string())),
            ("RfcACuentaTerceros", p.a_cuenta_de.clone()),
            ("RfcEmisor", emisor),
            ("RfcReceptor", receptor),
            ("RfcSolicitante", Some(rfc.to_owned())),
            ("TipoComprobante", tipo.map(str::to_owned)),
            ("TipoSolicitud", Some(contenido.to_owned())),
        ];
        Ok(Preparada {
            operacion: if p.emitidos {
                "SolicitaDescargaEmitidos"
            } else {
                "SolicitaDescargaRecibidos"
            },
            atributos: atributos
                .into_iter()
                .filter_map(|(n, v)| Some((n, v?)))
                .collect(),
            receptores,
        })
    }
}

/// Una consulta que cumple las reglas del servicio.
pub(crate) struct Preparada {
    pub(crate) operacion: &'static str,
    pub(crate) atributos: Vec<(&'static str, String)>,
    pub(crate) receptores: Vec<String>,
}

impl Periodo {
    /// Revisa las reglas y devuelve el estado que se pedirá.
    fn revisar(&self) -> Result<Estado, ConsultaInvalida> {
        if self.inicio >= self.fin {
            return Err(ConsultaInvalida::Periodo);
        }
        let mut rfcs = self.contrapartes.iter().chain(&self.a_cuenta_de);
        if let Some(rfc) = rfcs.find(|rfc| !es_rfc(rfc)) {
            return Err(ConsultaInvalida::Rfc(rfc.clone()));
        }
        if self.contrapartes.len() > if self.emitidos { 5 } else { 1 } {
            return Err(ConsultaInvalida::DemasiadasContrapartes);
        }
        let solo_vigentes = !self.emitidos && self.contenido == Contenido::Xml;
        match self.estado {
            None if solo_vigentes => Ok(Estado::Vigente),
            None => Ok(Estado::Todos),
            Some(Estado::Todos | Estado::Cancelado) if solo_vigentes => {
                Err(ConsultaInvalida::XmlRecibidosCancelados)
            }
            Some(estado) => Ok(estado),
        }
    }
}

fn es_folio(texto: &str) -> bool {
    let forma = |(i, b): (usize, u8)| match i {
        8 | 13 | 18 | 23 => b == b'-',
        _ => b.is_ascii_hexdigit(),
    };
    texto.len() == 36 && texto.bytes().enumerate().all(forma)
}

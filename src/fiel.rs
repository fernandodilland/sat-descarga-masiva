use crate::{Error, ErrorFiel};
use base64::{Engine as _, prelude::BASE64_STANDARD};
use pkcs8::DecodePrivateKey;
use rsa::{Pkcs1v15Sign, PrivateKey, PublicKey, pkcs8::DecodePublicKey};
use sha1::{Digest, Sha1};
use std::{
    fmt,
    time::{SystemTime, UNIX_EPOCH},
};
use x509_cert::{Certificate, attr::AttributeTypeAndValue, der::Decode, der::Encode, name::Name};

/// Una e.firma (antes FIEL) lista para firmar.
///
/// ```no_run
/// use sat_descarga_masiva::Fiel;
/// use std::{fs, time::SystemTime};
///
/// let fiel = Fiel::new(&fs::read("efirma.cer")?, &fs::read("efirma.key")?, "contraseña")?;
/// assert!(fiel.es_vigente(SystemTime::now()));
/// println!("Descargando las facturas de {}", fiel.rfc());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct Fiel {
    rfc: String,
    emisor: String,
    numero_serie: String,
    certificado: String,
    vigencia: (SystemTime, SystemTime),
    llave: PrivateKey,
}

impl Fiel {
    /// Abre la e.firma con el contenido de los archivos `.cer` y `.key` que
    /// entrega el SAT y su contraseña.
    ///
    /// # Errors
    ///
    /// Si algún archivo no es válido, la contraseña es incorrecta, los archivos
    /// no son pareja o el certificado es un sello digital.
    pub fn new(cer: &[u8], key: &[u8], password: &str) -> Result<Self, ErrorFiel> {
        let certificado = Certificate::from_der(cer).map_err(|_| ErrorFiel::Certificado)?;
        let datos = certificado.tbs_certificate();
        let titular = nombre(datos.subject());
        let dato = |clave| {
            titular
                .iter()
                .find(|(c, _)| c == clave)
                .map(|(_, valor)| valor)
        };

        // Solo los sellos digitales indican una sucursal.
        if dato("OU").is_some() {
            return Err(ErrorFiel::EsSello);
        }
        // En las personas morales sigue el RFC del representante: `RFC / RFC`.
        let rfc = dato("x500UniqueIdentifier")
            .and_then(|valor| valor.split('/').next())
            .map(|rfc| rfc.trim().to_uppercase())
            .filter(|rfc| es_rfc(rfc))
            .ok_or(ErrorFiel::SinRfc)?;

        let publica = datos
            .subject_public_key_info()
            .to_der()
            .ok()
            .and_then(|der| PublicKey::from_public_key_der(&der).ok())
            .ok_or(ErrorFiel::Certificado)?;
        let llave =
            PrivateKey::from_pkcs8_encrypted_der(key, password).map_err(|_| ErrorFiel::Llave)?;
        if PublicKey::from(&llave) != publica {
            return Err(ErrorFiel::NoCorresponden);
        }

        let emisor = nombre(datos.issuer())
            .into_iter()
            .map(|(clave, valor)| format!("{clave}={}", escapar_nombre(&valor)))
            .collect::<Vec<_>>()
            .join(",");
        let validez = datos.validity();
        Ok(Self {
            rfc,
            emisor,
            numero_serie: decimal(datos.serial_number().as_bytes()),
            certificado: BASE64_STANDARD.encode(cer),
            vigencia: (
                UNIX_EPOCH + validez.not_before.to_unix_duration(),
                UNIX_EPOCH + validez.not_after.to_unix_duration(),
            ),
            llave,
        })
    }

    /// El RFC del titular.
    #[must_use]
    pub fn rfc(&self) -> &str {
        &self.rfc
    }

    /// Indica si el certificado es vigente en ese instante. No consulta si fue
    /// revocado.
    #[must_use]
    pub fn es_vigente(&self, instante: SystemTime) -> bool {
        (self.vigencia.0..=self.vigencia.1).contains(&instante)
    }

    /// El certificado, en base64.
    pub(crate) fn certificado(&self) -> &str {
        &self.certificado
    }

    /// El número de serie, en decimal.
    pub(crate) fn numero_serie(&self) -> &str {
        &self.numero_serie
    }

    /// El nombre de la autoridad que emitió el certificado.
    pub(crate) fn emisor(&self) -> &str {
        &self.emisor
    }

    /// La firma RSA con SHA-1, en base64.
    pub(crate) fn firmar(&self, mensaje: &str) -> Result<String, Error> {
        let resumen = Sha1::digest(mensaje);
        let firma = self.llave.sign(Pkcs1v15Sign::new::<Sha1>(), &resumen);
        firma
            .map(|f| BASE64_STANDARD.encode(f))
            .map_err(|_| Error::Firma)
    }
}

impl fmt::Debug for Fiel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Fiel")
            .field("rfc", &self.rfc)
            .finish_non_exhaustive()
    }
}

pub(crate) fn es_rfc(texto: &str) -> bool {
    let letra = |c: char| c.is_ascii_alphanumeric() || matches!(c, '&' | 'Ñ');
    (12..=13).contains(&texto.chars().count()) && texto.chars().all(letra)
}

/// Las partes de un nombre, en el orden y con las claves que usa OpenSSL.
fn nombre(nombre: &Name) -> Vec<(String, String)> {
    let parte = |parte: &AttributeTypeAndValue| {
        let oid = parte.oid.to_string();
        let clave = match oid.as_str() {
            "2.5.4.3" => "CN",
            "2.5.4.5" => "serialNumber",
            "2.5.4.6" => "C",
            "2.5.4.7" => "L",
            "2.5.4.8" => "ST",
            "2.5.4.9" => "street",
            "2.5.4.10" => "O",
            "2.5.4.11" => "OU",
            "2.5.4.17" => "postalCode",
            "2.5.4.41" => "name",
            "2.5.4.45" => "x500UniqueIdentifier",
            "1.2.840.113549.1.9.1" => "emailAddress",
            "1.2.840.113549.1.9.2" => "unstructuredName",
            otro => otro,
        };
        (
            clave.to_owned(),
            String::from_utf8_lossy(parte.value.value()).into_owned(),
        )
    };
    nombre.iter().map(parte).collect()
}

/// Escapa los caracteres con significado propio, según el RFC 4514.
fn escapar_nombre(valor: &str) -> String {
    let mut salida = String::with_capacity(valor.len());
    for c in valor.chars() {
        match c {
            '\\' => salida.push_str("\\5C"),
            '"' => salida.push_str("\\22"),
            '+' => salida.push_str("\\2b"),
            ',' => salida.push_str("\\2c"),
            ';' => salida.push_str("\\3b"),
            '<' => salida.push_str("\\3c"),
            '=' => salida.push_str("\\3d"),
            '>' => salida.push_str("\\3e"),
            c => salida.push(c),
        }
    }
    salida
}

/// Escribe en decimal un entero sin signo de cualquier tamaño.
fn decimal(bytes: &[u8]) -> String {
    // Dígitos decimales, del menos al más significativo.
    let mut digitos = vec![0_u8];
    for byte in bytes {
        let mut acarreo = u16::from(*byte);
        for digito in &mut digitos {
            acarreo += u16::from(*digito) * 256;
            *digito = (acarreo % 10).to_le_bytes()[0];
            acarreo /= 10;
        }
        while acarreo > 0 {
            digitos.push((acarreo % 10).to_le_bytes()[0]);
            acarreo /= 10;
        }
    }
    digitos.iter().rev().map(|d| char::from(b'0' + d)).collect()
}

#[cfg(test)]
mod tests {
    use super::{decimal, escapar_nombre};

    #[test]
    fn escribe_enteros_grandes() {
        assert_eq!(decimal(&[]), "0");
        assert_eq!(decimal(&[0, 1, 0]), "256");
        assert_eq!(decimal(&[0xff; 16]), u128::MAX.to_string());
    }

    #[test]
    fn escapa_los_nombres() {
        assert_eq!(escapar_nombre("A, B=C"), "A\\2c B\\3dC");
    }
}

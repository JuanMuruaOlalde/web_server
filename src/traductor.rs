use fluent::{FluentArgs, FluentError, FluentResource};
use fluent_bundle::concurrent::FluentBundle;
use fluent_syntax::parser::ParserError;
use std::fmt;
use std::fmt::Display;
//use log::{debug, error, info, trace, warn};
use log::{debug, trace, warn};
use std::{collections::HashMap, fs};
use unic_langid::{LanguageIdentifier, langid};

pub struct Traductor {
    conjuntos_de_traduccion: HashMap<LanguageIdentifier, FluentBundle<FluentResource>>,
    idioma_activo: LanguageIdentifier,
}

impl Traductor {
    pub fn inicializar() -> Self {
        let mut conjuntos_de_traduccion = HashMap::new();
        match cargar_conjunto_de_traducciones(langid!("es-ES"), "locales/es-ES.ftl") {
            Ok(conjunto) => {
                conjuntos_de_traduccion.insert(langid!("es-ES"), conjunto);
            }
            Err(err) => {
                warn!(
                    "No se han podido cargar las traducciones para el idioma es-ES : {:?}",
                    err
                );
            }
        }
        match cargar_conjunto_de_traducciones(langid!("en-US"), "locales/en-US.ftl") {
            Ok(conjunto) => {
                conjuntos_de_traduccion.insert(langid!("en-US"), conjunto);
            }
            Err(err) => {
                warn!(
                    "No se han podido cargar las traducciones para el idioma en-US : {:?}",
                    err
                );
            }
        }

        Self {
            conjuntos_de_traduccion,
            idioma_activo: langid!("es-ES"),
        }
    }

    pub fn traducir(&self, id_mensaje: &str, args: Option<&FluentArgs>) -> String {
        match self.conjuntos_de_traduccion.get(&self.idioma_activo) {
            Some(traducciones) => {
                match traducciones.get_message(id_mensaje) {
                    Some(mensaje) => {
                        match mensaje.value() {
                            Some(value) => {
                                let mut errores: Vec<FluentError> = vec![];
                                let texto = traducciones.format_pattern(value, args, &mut errores);
                                if errores.is_empty() {
                                    return texto.to_string();
                                } else {
                                    debug!(
                                        "Error al traducir {id_mensaje} a {} : {:?}",
                                        &self.idioma_activo, errores
                                    );
                                    return String::from(id_mensaje);
                                };
                            }
                            None => {
                                debug!(
                                    "Falta value para {id_mensaje} en el idioma {}",
                                    self.idioma_activo
                                );
                                return String::from(id_mensaje);
                            }
                        };
                    }
                    None => {
                        warn!(
                            "Falta message para {id_mensaje} en el idioma {}",
                            self.idioma_activo
                        );
                        return String::from(id_mensaje);
                    }
                };
            }
            None => {
                warn!("Faltan traducciones para el idioma {}", self.idioma_activo);
                return String::from(id_mensaje);
            }
        };
    }
}

fn cargar_conjunto_de_traducciones(
    idioma: LanguageIdentifier,
    path: &str,
) -> Result<FluentBundle<FluentResource>, ErrorEnTraductor> {
    let contenido = match fs::read_to_string(path) {
        Ok(string_leido) => {
            trace!("Se ha leido el archivo {path} para el idioma {idioma}");
            string_leido
        }
        Err(err) => {
            let mensaje =
                format!("Ha fallado la lectura del archivo {path} para el idioma {idioma} : {err}");
            debug!("{}", &mensaje);
            return Err(ErrorEnTraductor::Archivo(err));
        }
    };
    let recurso = match FluentResource::try_new(contenido) {
        Ok(recurso_generado) => {
            trace!("Se han creado los recursos de tradución para el idioma {idioma}");
            recurso_generado
        }
        Err(err) => {
            debug!(
                "Ha fallado la conversión a recursos de tradución para el idioma {idioma} : {:?}",
                err
            );
            return Err(ErrorEnTraductor::Recursos(err.1));
        }
    };
    let nombre_idioma = format!("{idioma}");
    let mut traducciones = FluentBundle::new_concurrent(vec![idioma]);
    match traducciones.add_resource(recurso) {
        Ok(_) => {
            trace!("Se ha creado el conjunto de traduciones para el idioma {nombre_idioma}");
            return Ok(traducciones);
        }
        Err(err) => {
            debug!(
                "Ha fallado la creación del conjunto de traduciones para el idioma {nombre_idioma}"
            );
            return Err(ErrorEnTraductor::Conjunto(err));
        }
    };
}

#[derive(Debug)]
enum ErrorEnTraductor {
    Archivo(std::io::Error),
    Recursos(Vec<ParserError>),
    Conjunto(Vec<FluentError>),
}

impl Display for ErrorEnTraductor {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErrorEnTraductor::Archivo(informacion) => write!(f, "({} : {})", self, informacion),
            ErrorEnTraductor::Conjunto(informacion) => write!(f, "({} : {:?})", self, informacion),
            ErrorEnTraductor::Recursos(informacion) => write!(f, "({} : {:?})", self, informacion),
        }
    }
}

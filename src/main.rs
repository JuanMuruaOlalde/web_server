use fluent::FluentArgs;
use log::{debug, error, info, trace, warn};
use log4rs;
use std::{
    fs,
    io::{BufReader, prelude::*},
    net::{TcpListener, TcpStream},
    sync::LazyLock,
    thread::sleep,
    time,
};

use web_server::ConjuntoDeHilos;

mod traductor;
use crate::traductor::Traductor;
pub static TRADUCTOR: LazyLock<Traductor> = std::sync::LazyLock::new(|| Traductor::inicializar());

const SERVIDOR_DIRECCION_IP: &'static str = "127.0.0.1";
const SERVIDOR_PUERTO: &'static str = "7878";

fn main() {
    log4rs::init_file("config/log4rs.yaml", Default::default()).unwrap();

    let mut escuchando_en = FluentArgs::new();
    escuchando_en.set(
        "puerto",
        format!("{SERVIDOR_DIRECCION_IP}:{SERVIDOR_PUERTO}"),
    );
    let receptor = match TcpListener::bind(format!("{SERVIDOR_DIRECCION_IP}:{SERVIDOR_PUERTO}")) {
        Err(err) => {
            error!("Problemas al intentar activar puerto para recibir conexiones: {err}");
            panic!(
                "{}",
                TRADUCTOR.traducir(
                    "error_al_activar_puerto_para_recibir_conexiones",
                    Some(&escuchando_en)
                )
            )
        }
        Ok(r) => {
            info!(
                "El servidor web está escuchando en {}",
                format!("{SERVIDOR_DIRECCION_IP}:{SERVIDOR_PUERTO}")
            );
            println!(
                "{}",
                TRADUCTOR.traducir(
                    "se_ha_activado_puerto_para_recibir_conexiones",
                    Some(&escuchando_en)
                )
            );
            r
        }
    };
    let hilos = ConjuntoDeHilos::new(4);
    let cantidad_de_peticiones_antes_de_parar = 5;
    for conexion_recibida in receptor
        .incoming()
        .take(cantidad_de_peticiones_antes_de_parar)
    {
        match conexion_recibida {
            Ok(p) => {
                hilos.ejecutar(|| procesar_conexion(p));
            }
            Err(err) => warn!("Se ha recibido una petición de conexión erronea: {err}"),
        };
    }
    info!(
        "Se va a detener el conjunto de hilos de trabajo tras la prueba en que se han atendido {cantidad_de_peticiones_antes_de_parar} peticiones."
    );
}

fn procesar_conexion(conexion: TcpStream) {
    let peticion_http: Vec<_> = BufReader::new(&conexion)
        .lines()
        .map(|resultado| match resultado {
            Ok(r) => r,
            Err(err) => {
                debug!("Problemas al leer una linea en una petición: {err}");
                String::from("...problem reading from the stream...incorrect line...")
            }
        })
        .take_while(|linea| !linea.is_empty())
        .collect();
    if let Some(primera_linea_de_la_peticion) = peticion_http.first() {
        trace!("Recibida una peticion: {primera_linea_de_la_peticion:?}");
        // let mut contenido_de_la_peticion = FluentArgs::new();
        // contenido_de_la_peticion.set("contenido", format!("{peticion_http:#?}"));
        // let timestamp = chrono::Local::now();
        // println!(
        //     "[{timestamp}] {}",
        //     TRADUCTOR.traducir(
        //         "el_contenido_de_la_peticion_es",
        //         Some(&contenido_de_la_peticion)
        //     )
        // );
        match &primera_linea_de_la_peticion[..] {
            "GET / HTTP/1.1" => {
                let respuesta = RespuestaHttp {
                    codigo: String::from("HTTP/1.1 200 OK"),
                    path_contenido_a_enviar: String::from("web/index.html"),
                };
                contestar(conexion, respuesta);
            }
            "GET /favicon.ico HTTP/1.1" => {
                //TODO : Enviar el favicon
                trace!("Ignorada petición de favicon");
            }
            "GET /algoquecuestatiempo HTTP/1.1" => {
                let respuesta = RespuestaHttp {
                    codigo: String::from("HTTP/1.1 200 OK"),
                    path_contenido_a_enviar: String::from("web/algoquecuestatiempo.html"),
                };
                sleep(time::Duration::from_secs(15));
                contestar(conexion, respuesta);
            }
            _ => {
                let respuesta = RespuestaHttp {
                    codigo: String::from("HTTP/1.1 404 NOT FOUND"),
                    path_contenido_a_enviar: String::from("web/404.html"),
                };
                contestar(conexion, respuesta);
            }
        };
    };
}

struct RespuestaHttp {
    codigo: String,
    path_contenido_a_enviar: String,
}

fn contestar(mut conexion: TcpStream, respuesta: RespuestaHttp) {
    match fs::read_to_string(&respuesta.path_contenido_a_enviar) {
        Err(err) => warn!(
            "Problemas al leer archivo que se iba a enviar como respuesta: {}\r\n{err}",
            respuesta.path_contenido_a_enviar
        ),
        Ok(contenido) => {
            let tamaño = contenido.len();
            let respuesta_http = format!(
                "{}\r\nContent-Length: {tamaño}\r\n\r\n{contenido}",
                respuesta.codigo
            );
            match conexion.write_all(respuesta_http.as_bytes()) {
                Ok(_) => trace!("Enviada respuesta: {}", respuesta.codigo),
                Err(err) => warn!("Problemas al enviar respuesta: {err}"),
            }
        }
    };
}

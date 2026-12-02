use fluent::FluentArgs;
use log::{debug, error, info, trace, warn};
use log4rs;
use std::net::{TcpListener, TcpStream};
use std::sync::LazyLock;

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
        Ok(r) => {
            info!(
                "El servidor web está escuchando en {}",
                format!("{SERVIDOR_DIRECCION_IP}:{SERVIDOR_PUERTO}")
            );
            println!(
                "{}",
                TRADUCTOR.traducir(
                    "se_ha_activado_puerto_para_recibir_peticiones",
                    Some(&escuchando_en)
                )
            );
            r
        }
        Err(err) => {
            error!("Al intentar activar puerto para recibir peticiones, ha sucedido esto: {err}");
            panic!(
                "{}",
                TRADUCTOR.traducir(
                    "error_al_activar_puerto_para_recibir_peticiones",
                    Some(&escuchando_en)
                )
            )
        }
    };
    for peticion_recibida in receptor.incoming() {
        match peticion_recibida {
            Ok(p) => procesar_peticion(p),
            Err(err) => error!("Al procesar una peticion: {err}"),
        };
    }
}

fn procesar_peticion(peticion: TcpStream) {
    println!("{}", TRADUCTOR.traducir("conexion_establecida", None));
}

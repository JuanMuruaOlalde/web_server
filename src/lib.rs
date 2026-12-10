use log::{error, info};
use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
};

pub struct ConjuntoDeHilos {
    hilos_de_trabajo: Vec<Trabajador>,
    tx: Option<mpsc::Sender<Trabajo>>,
}

impl ConjuntoDeHilos {
    /// # Panics
    /// No tiene sentido crear un conjunto de 0 hilos. El conjunto ha de tener 1 hilo o más.
    pub fn new(cuantos_hilos: usize) -> ConjuntoDeHilos {
        assert!(cuantos_hilos > 0);
        let mut hilos_de_trabajo = Vec::with_capacity(cuantos_hilos);
        let (tx, rx) = mpsc::channel();
        let rx = Arc::new(Mutex::new(rx));
        for id in 0..cuantos_hilos {
            match Trabajador::new(id, Arc::clone(&rx)) {
                Err(_) => (),
                Ok(t) => hilos_de_trabajo.push(t),
            }
        }
        assert!(!hilos_de_trabajo.is_empty());
        info!("Activados {} hilos de trabajo.", hilos_de_trabajo.len());
        ConjuntoDeHilos {
            hilos_de_trabajo,
            tx: Some(tx),
        }
    }

    /// PANIC
    /// Puede fallar si el hilo de algún otro trabajador deja bloqueado el receptor de trabajos.
    pub fn ejecutar<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        match &self.tx {
            None => (),
            Some(tx) => {
                match tx.send(Box::new(f)) {
                    Err(_) => (), // No se espera que falle el envio de un trabajo.
                    Ok(_) => (),
                }
            }
        }
    }
}

impl Drop for ConjuntoDeHilos {
    fn drop(&mut self) {
        drop(self.tx.take());
        for trabajador in &mut self.hilos_de_trabajo.drain(..) {
            match trabajador.hilo.join() {
                Err(err) => error!(
                    "No se ha podido detener el hilo de trabajo id{} : {:?}",
                    trabajador.id, err
                ),
                Ok(_) => info!("Se ha detenido el hilo de trabajo id{}", trabajador.id),
            };
        }
    }
}

type Trabajo = Box<dyn FnOnce() + Send + 'static>;

struct Trabajador {
    id: usize,
    hilo: thread::JoinHandle<()>, //hilo: thread::JoinHandle<Arc<std::sync::Mutex<std::sync::mpsc::Receiver<Trabajo>>>>,
}

impl Trabajador {
    fn new(
        id: usize,
        rx: Arc<std::sync::Mutex<std::sync::mpsc::Receiver<Trabajo>>>,
    ) -> Result<Trabajador, std::io::Error> {
        match thread::Builder::new().spawn(move || {
            loop {
                // match rx.lock() {
                //     Err(err) => {
                //         error!("No ha sido posible atender una peticion de trabajo : {err}")
                //     }
                //     Ok(rx) => match rx.recv() {
                //         Err(_) => break, // Normalmente no falla la recepción de un trabajo. Si lo hace es porque estamos cerrando el servidor.
                //         Ok(trabajo) => trabajo(),
                //     },
                // } // Poniendo la ejecución dentro del bloque del Mutex, este NO SE LIBERA hasta que termina de ejecutarse el trabajo.

                // let mensaje = rx.lock().unwrap().recv(); // PANIC - Puede fallar si el hilo de algún otro trabajador deja colgado el receptor de trabajos.
                // match mensaje {
                //     Err(_) => break, // Normalmente no falla la recepción de un trabajo. Si lo hace es porque estamos cerrando el servidor.
                //     Ok(trabajo) => trabajo(),
                // }

                let mensaje: Result<_, _> = match rx.lock() {
                    Err(err) => Err(error!(
                        "No ha sido posible atender una peticion de trabajo : {err}"
                    )),
                    Ok(rx) => match rx.recv() {
                        Err(_) => Err(()),
                        Ok(mensaje) => Ok(mensaje),
                    },
                };
                match mensaje {
                    Err(_) => break, // Normalmente no falla la recepción de un trabajo. Si lo hace es porque estamos cerrando el servidor.
                    Ok(trabajo) => trabajo(),
                }
            }
        }) {
            Err(err) => Err(err), // No ha sido posible crear el trabajador.
            Ok(hilo) => Ok(Trabajador { id, hilo }),
        }
    }
}

use log::error;
use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
};

pub struct ConjuntoDeHilos {
    hilos: Vec<Trabajador>,
    tx: mpsc::Sender<Trabajo>,
}

impl ConjuntoDeHilos {
    /// # Panics
    /// No tiene sentido crear un conjunto de 0 hilos. El conjunto ha de tener 1 hilo o más.
    pub fn new(cuantos_hilos: usize) -> ConjuntoDeHilos {
        assert!(cuantos_hilos > 0);
        let mut hilos = Vec::with_capacity(cuantos_hilos);
        let (tx, rx) = mpsc::channel();
        let rx = Arc::new(Mutex::new(rx));
        for id in 0..cuantos_hilos {
            match Trabajador::new(id, Arc::clone(&rx)) {
                Err(_) => (),
                Ok(t) => hilos.push(t),
            }
        }
        assert!(hilos.len() > 0);
        ConjuntoDeHilos { hilos, tx }
    }

    /// PANIC
    /// Puede fallar si el hilo de algún otro trabajador deja bloqueado el receptor de trabajos.
    pub fn ejecutar<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        // No se espera que falle el envio de un trabajo.
        match self.tx.send(Box::new(f)) {
            Err(_) => (),
            Ok(_) => (),
        };
    }
}

type Trabajo = Box<dyn FnOnce() + Send + 'static>;

struct Trabajador {
    id: usize,
    hilo: thread::JoinHandle<Arc<std::sync::Mutex<std::sync::mpsc::Receiver<Trabajo>>>>,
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
                //         Err(_) => (), // No se espera que falle la recepción de un trabajo.
                //         Ok(trabajo_a_ejecutar) => trabajo_a_ejecutar(),
                //     },
                // } // Poniendo la ejecución dentro del bloque del Mutex, este NO SE LIBERA hasta que termina de ejecutarse el trabajo.

                // let trabajo_a_ejecutar = rx.lock().unwrap().recv(); // PANIC - Puede fallar si el hilo de algún otro trabajador deja colgado el receptor de trabajos.
                // match trabajo_a_ejecutar {
                //     Err(_) => (), // No se espera que falle la recepción de un trabajo.
                //     Ok(trabajo) => trabajo(),
                // }

                let trabajo_a_ejecutar: Result<_, _> = match rx.lock() {
                    Err(err) => Err(error!(
                        "No ha sido posible atender una peticion de trabajo : {err}"
                    )),
                    Ok(rx) => match rx.recv() {
                        Err(_) => Err(()), // No se espera que falle la recepción de un trabajo.
                        Ok(trabajo) => Ok(trabajo),
                    },
                };
                match trabajo_a_ejecutar {
                    Err(_) => (),
                    Ok(trabajo) => trabajo(),
                }
            }
        }) {
            Err(err) => Err(err), // No ha sido posible crear el trabajador.
            Ok(hilo) => Ok(Trabajador { id, hilo }),
        }
    }
}

use crate::comunicacion::ClienteTcp;
use eframe::egui;
use tokio::runtime::Runtime;

pub struct User {
    pub user: String,
    pub password: String,
    pantalla: u8,
    runtime: Runtime,
}

impl User {
    pub fn new() -> Self {
        let run = Runtime::new().unwrap();
        Self {
            user: String::new(),
            password: String::new(),
            pantalla: 0,
            runtime: run,
        }
    }

    pub fn main(&mut self, ui: &mut egui::Ui, clien: &mut ClienteTcp) -> (bool, Vec<String>) {
        let mut enviar = false;
        let mut dato = Vec::new();
        let modo;

        if self.pantalla == 0 {
            ui.heading("Iniciar sesion");
            ui.add_space(20.0);

            ui.label("Usuario:");
            ui.text_edit_singleline(&mut self.user);

            ui.label("Password:");
            ui.text_edit_singleline(&mut self.password);

            ui.add_space(20.0);
            if ui.button("Registrarse").clicked() {
                self.pantalla = 1;
            }

            ui.add_space(20.0);
            if ui.button("Iniciar sesion").clicked() {
                let datos = self.runtime
                    .block_on(clien.user(self.user.as_bytes(), self.password.as_bytes(), 1))
                    .unwrap();

                if datos.0 {
                    enviar = true;
                    dato = datos.1;
                }
            }
        } else if self.pantalla == 1 {
            ui.heading("Registrarse");
            ui.add_space(20.0);

            ui.label("Usuario:");
            ui.text_edit_singleline(&mut self.user);

            ui.label("Password:");
            ui.text_edit_singleline(&mut self.password);

            ui.add_space(20.0);
            if ui.button("Registrarse").clicked() {
                modo = self.runtime
                    .block_on(clien.etc(self.user.as_bytes(), self.password.as_bytes(), 3))
                    .unwrap();
                if modo {
                    self.pantalla = 0;
                }
                self.user.clear();
                self.password.clear();
            }
        }

        if enviar {
            (enviar, dato)
        } else {
            (false, Vec::new())
        }
    }
}

use crate::comunicacion::ClienteTcp;
use eframe::egui;
use tokio::runtime::Runtime;

pub struct User {
    pub user: String,
    pub password: String,
    pub runtime: Runtime,
}

impl User {
    pub fn new() -> Self {
        let run = Runtime::new().unwrap();
        Self {
            user: String::new(),
            password: String::new(),
            runtime: run,
        }
    }

    pub fn main(&mut self, ui: &mut egui::Ui, clien: &mut ClienteTcp) -> bool {
        let mut enviar = false;

        ui.heading("Iniciar sesion");
        ui.add_space(20.0);

        ui.label("Usuario:");
        ui.text_edit_singleline(&mut self.user);

        ui.label("Password:");
        ui.text_edit_singleline(&mut self.password);

        ui.add_space(20.0);
        if ui.button("Enviar").clicked() {
            self.runtime
                .block_on(clien.user(self.user.as_bytes(), self.password.as_bytes(), 1))
                .unwrap();
            enviar = true;
        }

        enviar
    }
}

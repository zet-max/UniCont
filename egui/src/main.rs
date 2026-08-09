use eframe::egui;
use rfd::FileDialog;
use tokio::runtime::Runtime;
// use eframe::egui::Color32;
// use eframe::egui::RichText;

mod comunicacion;
pub mod template;
pub mod user;

use comunicacion::ClienteTcp;
use template::{Plantillas, Template};
use user::User;

fn main() -> eframe::Result {
    let opciones = eframe::NativeOptions::default();

    eframe::run_native(
        "All-to-one",
        opciones,
        Box::new(|_cc| Ok(Box::new(Miapp::default()))),
    )
}

struct Miapp {
    arch_selec: Option<std::path::PathBuf>,
    preview_arch: Option<egui::TextureHandle>,
    bytes_arch: Option<Vec<u8>>,
    enviado: bool,
    botun: u8,
    clien: ClienteTcp,
    runtime: Runtime,
    user: User,
    template: Template,
}

impl Default for Miapp {
    fn default() -> Self {
        let runtame = Runtime::new().unwrap();
        let clien = runtame
            .block_on(ClienteTcp::conectar("127.0.0.1:12345"))
            .expect("Fallo la coneccion al server");
        Self {
            arch_selec: None,
            preview_arch: None,
            bytes_arch: None,
            enviado: false,
            botun: 2,
            clien: clien,
            runtime: runtame,
            user: User::new(),
            template: Template::new(),
        }
    }
}

impl eframe::App for Miapp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let mut visuales = egui::Visuals::dark();
        visuales.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(58, 90, 64); // verde acento
        visuales.widgets.inactive.fg_stroke = egui::Stroke::new(3.0, egui::Color32::WHITE);
        visuales.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(74, 110, 80);
        visuales.widgets.active.weak_bg_fill = egui::Color32::from_rgb(45, 70, 50);
        ctx.set_visuals(visuales);

        ui.style_mut().spacing.button_padding = egui::vec2(40.0, 10.0);

        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                if self.botun == 0 {
                    if self.user.main(ui, &mut self.clien) {
                        self.botun = 1
                    }
                }

                if self.botun == 1 {
                    let ancho = (ui.available_width() * 0.6).clamp(200.0, 700.0);
                    let alto = (ui.available_height() * 0.3).clamp(100.0, 400.0);
                    let tam = (ui.available_width() / 25.0).clamp(18.0, 64.0);

                    if ui
                        .add_sized(
                            [ancho, alto],
                            egui::Button::new(egui::RichText::new("Inicio de cheque").size(tam)),
                        )
                        .clicked()
                    {
                        self.botun = 2
                    }

                    if ui
                        .add_sized(
                            [ancho, alto],
                            egui::Button::new(egui::RichText::new("todos los cheques").size(tam)),
                        )
                        .clicked()
                    {
                        self.botun = 4
                    }

                    if ui
                        .add_sized(
                            [ancho, alto],
                            egui::Button::new(
                                egui::RichText::new(
                                    "Extraer datos de:\nPickTrace, DataTech, QuickBooks",
                                )
                                .size(tam),
                            ),
                        )
                        .clicked()
                    {
                        self.botun = 5
                    }
                }

                if self.botun == 2 {
                    match self.template.main(ui, Vec::new(), &mut self.clien) {
                        Ok(texto) => {
                            if texto != (Plantillas { formatos: Vec::new() }) {
                                println!("{:?}", texto);
                            }
                        }
                        Err(e) => eprintln!("Error parseando plantillas: {}", e), // <- esto te va a confirmar el bug exacto
                    }
                }

                if self.botun == 3 {
                    let ancho = (ui.available_width() * 0.4).clamp(100.0, 400.0);
                    let alto = (ui.available_height() * 0.1).clamp(50.0, 300.0);
                    let tam = (ui.available_width() / 18.0).clamp(10.0, 64.0);

                    ui.add_space(60.0);
                    ui.heading("Selecciona tu archivo");
                    ui.add_space(20.0);

                    if ui.button("Buscar archivo").clicked() {
                        self.arch_selec = FileDialog::new()
                            .add_filter("aceptado", &["png", "jpg", "jpeg", "pdf"])
                            .pick_file();
                        if let Some(ruta) = &self.arch_selec {
                            let bytes = std::fs::read(&ruta).unwrap();
                            let image = image::load_from_memory(&bytes);
                            let rgba = image.unwrap().to_rgba8();
                            let tamano = [rgba.width() as usize, rgba.height() as usize];
                            let pixeles = rgba.as_flat_samples();
                            let color_image = egui::ColorImage::from_rgba_unmultiplied(
                                tamano,
                                pixeles.as_slice(),
                            );
                            self.preview_arch = Some(ui.ctx().load_texture(
                                "preview",
                                color_image,
                                egui::TextureOptions::default(),
                            ));
                            self.bytes_arch = Some(bytes);
                        }
                    }

                    ui.add_space(20.0);

                    if let Some(textura) = &self.preview_arch {
                        let max = ui.available_width().min(ui.available_height()) * 0.7;
                        ui.add(egui::Image::new(textura).fit_to_exact_size(egui::vec2(max, max)));
                        ui.add_space(20.0);
                    }

                    if self.arch_selec.is_some() {
                        if ui
                            .add_sized(
                                [ancho, alto],
                                egui::Button::new(egui::RichText::new("Enviar").size(tam)),
                            )
                            .clicked()
                        {
                            if let Some(msj) = &self.bytes_arch {
                                self.runtime.block_on(self.clien.enviar(msj, 1)).unwrap();
                            }
                            self.enviado = true;
                        }
                    }

                    if ui
                        .add_sized(
                            [ancho, alto],
                            egui::Button::new(egui::RichText::new("Salir").size(tam))
                                .fill(egui::Color32::from_rgb(255, 40, 40)),
                        )
                        .clicked()
                    {
                        self.botun = 1
                    }
                }
                if self.botun == 4 {
                    println!("Esto sigue en desarrollo por favor espere");
                    if ui
                        .add_sized(
                            [200.0, 45.0],
                            egui::Button::new(egui::RichText::new("Salir").size(20.0))
                                .fill(egui::Color32::from_rgb(255, 40, 40)),
                        )
                        .clicked()
                    {
                        self.botun = 1
                    }
                }
                if self.botun == 5 {
                    println!("Esto sigue en desarrollo por favor espere");
                    if ui
                        .add_sized(
                            [200.0, 45.0],
                            egui::Button::new(egui::RichText::new("Salir").size(20.0))
                                .fill(egui::Color32::from_rgb(255, 40, 40)),
                        )
                        .clicked()
                    {
                        self.botun = 1
                    }
                }
            });
        });
    }
}

// use eframe::egui;
// use egui_extras::{Column, TableBuilder};
//
// fn main() -> eframe::Result<()> {
//     let opciones = eframe::NativeOptions::default();
//
//     eframe::run_native(
//         "Prueba: lista dinamica + boton abajo",
//         opciones,
//         Box::new(|_cc| Ok(Box::new(MiApp::default()))),
//     )
// }
//
// #[derive(Default)]
// struct MiApp {
//     items: Vec<String>,
//     buffer: String,
// }
//
// impl eframe::App for MiApp {
//     fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
//         egui::CentralPanel::default().show(ui, |ui| {
//             ui.heading("Cosas agregadas");
//             ui.vertical_centered(|ui| {
//                 ui.separator();
//
//                 // 1) La tabla/lista se dibuja primero -> queda arriba
//                 //    y crece hacia abajo conforme agregas elementos.
//                 let mut a_eliminar: Option<usize> = None;
//
//                 TableBuilder::new(ui)
//                     .id_salt("tabla_items")
//                     .striped(true)
//                     .column(Column::remainder())
//                     .column(Column::auto())
//                     .body(|body| {
//                         body.rows(24.0, self.items.len(), |mut row| {
//                             let i = row.index();
//                             row.col(|ui| {
//                                 ui.label(&self.items[i]);
//                             });
//                             row.col(|ui| {
//                                 if ui.button("X").clicked() {
//                                     a_eliminar = Some(i);
//                                 }
//                             });
//                         });
//                     });
//
//                 if let Some(i) = a_eliminar {
//                     self.items.remove(i);
//                 }
//
//                 ui.separator();
//
//                 // 2) El boton de agregar se dibuja al final -> siempre
//                 //    queda justo debajo del ultimo elemento de la lista.
//                 ui.horizontal(|ui| {
//                     ui.text_edit_singleline(&mut self.buffer);
//                     if ui.button("+ Agregar").clicked() && !self.buffer.trim().is_empty() {
//                         self.items.push(self.buffer.trim().to_string());
//                         self.buffer.clear();
//                     }
//                 });
//             });
//         });
//     }
// }

use crate::comunicacion::ClienteTcp;
use eframe::egui;
use egui_extras::{Column, TableBuilder};
use rfd::FileDialog;
use serde::{Deserialize, Serialize};
use tokio::runtime::Runtime;

#[derive(PartialEq, Copy, Clone, Serialize, Deserialize, Debug)]
enum Tipe {
    #[serde(rename = "NUM")]
    Num,
    #[serde(rename = "STR")]
    Str,
}

#[derive(PartialEq, Copy, Clone, Serialize, Deserialize, Debug)]
enum Color {
    Black,
    White,
    Blue,
    Green,
}

#[derive(Serialize, Deserialize, Debug)]
struct Cor {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Color {
    fn texto(&self) -> &'static str {
        match self {
            Color::Black => "Black",
            Color::White => "White",
            Color::Blue => "Blue",
            Color::Green => "Green",
            // etc, segun tus variantes reales
        }
    }
}

pub struct Template {
    arch: Option<std::path::PathBuf>,
    pre_arch: Option<egui::TextureHandle>,
    by_arch: Option<Vec<u8>>,
    pantalla: i8,
    puntos: Vec<egui::Pos2>,
    cerrado: i8,
    datos_devolver: String,
    scalar: f32,
    text: String,
    tipes: String,
    color: Color,
    ancho_real: f32,
    alto_real: f32,
    pub items: Vec<String>,
    pub runtime: Runtime,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Celda {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Cabesera {
    columna: String,
    tipo: Tipe,
    celdas: Vec<Celda>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Formato {
    name: String,
    cabeseras: Vec<Cabesera>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Plantillas {
    pub formatos: Vec<Formato>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Datos {
    color_table: Color,
    perimeter: Cor,
    colums: usize,
    colum: Vec<(String, Tipe)>,
}

impl Template {
    pub fn new() -> Self {
        Self {
            arch: None,
            by_arch: None,
            pre_arch: None,
            items: Vec::new(),
            pantalla: 0,
            puntos: Vec::new(),
            cerrado: 0,
            datos_devolver: String::new(),
            scalar: 1.0,
            text: String::new(),
            tipes: String::new(),
            color: Color::Black,
            ancho_real: 0.0,
            alto_real: 0.0,
            runtime: Runtime::new().unwrap(),
        }
    }

    pub fn main(
        &mut self,
        ui: &mut egui::Ui,
        datos: Vec<String>,
        cliente_tcp: &mut ClienteTcp,
    ) -> serde_json::Result<Plantillas> {
        match self.pantalla {
            0 => self.lista_plan(ui, datos),
            1 => self.arch_fn(ui),
            2 => self.config_arch(ui, cliente_tcp),
            _ => {}
        }

        if !self.datos_devolver.is_empty() {
            return serde_json::from_str(&self.datos_devolver);
        } else {
            return Ok(Plantillas {
                formatos: Vec::new(),
            });
        }
    }

    fn lista_plan(&mut self, ui: &mut egui::Ui, datos: Vec<String>) {
        ui.label(egui::RichText::new("Seleccione la plantilla correspondiente").size(20.0));

        self.items = datos;
        let mut a_eliminar: Option<usize> = None;

        TableBuilder::new(ui)
            .id_salt("tabla_items")
            .striped(true)
            .column(Column::remainder())
            .column(Column::auto())
            .body(|body| {
                body.rows(24.0, self.items.len(), |mut row| {
                    let i = row.index();
                    row.col(|ui| {
                        ui.label(&self.items[i]);
                    });
                    row.col(|ui| {
                        if ui.button("X").clicked() {
                            a_eliminar = Some(i);
                        }
                    });
                });
            });

        if let Some(i) = a_eliminar {
            self.items.remove(i);
        }

        ui.separator();

        ui.horizontal(|ui| {
            if ui.button("+ Agregar").clicked() {
                self.pantalla = 1;
            }
        });
    }

    fn arch_fn(&mut self, ui: &mut egui::Ui) {
        if self.cerrado != 5 {
            ui.heading("Selecciona tu archivo");

            if ui.button("Buscar archivo").clicked() {
                self.arch = FileDialog::new()
                    .add_filter("imagen", &["png", "jpg", "jpeg"])
                    .pick_file();
                if let Some(ruta) = &self.arch {
                    let bytes = std::fs::read(&ruta).unwrap();
                    let image = image::load_from_memory(&bytes);
                    let rgba = image.unwrap().to_rgba8();
                    self.ancho_real = rgba.width() as f32;
                    self.alto_real = rgba.height() as f32;
                    let tamano = [rgba.width() as usize, rgba.height() as usize];
                    let pixeles = rgba.as_flat_samples();
                    let color_image =
                        egui::ColorImage::from_rgba_unmultiplied(tamano, pixeles.as_slice());
                    self.pre_arch = Some(ui.ctx().load_texture(
                        "preview",
                        color_image,
                        egui::TextureOptions::default(),
                    ));
                    self.by_arch = Some(bytes);
                }
            }

            ui.add_space(20.0);

            if let Some(textura) = &self.pre_arch {
                let max_dis = ui.available_width().min(ui.available_height());
                let max = max_dis * self.scalar;

                ui.label("Clic para agregar puntos. Doble clic para cerrar el perímetro.");

                ui.add(egui::Slider::new(&mut self.scalar, 0.2..=1.0));

                let response = ui.add(
                    egui::Image::new(textura)
                        .fit_to_exact_size(egui::vec2(max, max))
                        .sense(egui::Sense::click()),
                );

                let rect = response.rect;

                if response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        if self.cerrado == 0 {
                            let relativo = pos - rect.min.to_vec2();
                            let fraccion = egui::pos2(relativo.x / max, relativo.y / max);
                            self.puntos.push(fraccion);
                        }
                    }
                }

                if response.double_clicked() && self.puntos.len() > 2 {
                    self.cerrado = 1;
                }

                let painter = ui.painter_at(rect);

                let puntos_abs: Vec<egui::Pos2> = self.puntos.iter()
                    .map(|p| egui::pos2(p.x * max, p.y * max) + rect.min.to_vec2())
                    .collect();

                if puntos_abs.len() > 1 {
                    painter.add(egui::Shape::line(
                        puntos_abs.clone(),
                        egui::Stroke::new(2.0, egui::Color32::RED),
                    ));
                }

                if self.cerrado == 1 {
                    if let (Some(&primero), Some(&ultimo)) =
                        (puntos_abs.first(), puntos_abs.last())
                    {
                        painter.line_segment(
                            [ultimo, primero],
                            egui::Stroke::new(2.0, egui::Color32::RED),
                        );
                    }
                }

                for p in &puntos_abs {
                    painter.circle_filled(*p, 4.0, egui::Color32::YELLOW);
                }

                ui.add_space(20.0);
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                // Fila inferior de botones
                ui.horizontal(|ui| {
                    if ui
                        .add_sized([100.0, 35.0], egui::Button::new("Atrás"))
                        .clicked()
                    {
                        self.pantalla = 0;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_sized([100.0, 35.0], egui::Button::new("Sig."))
                            .clicked()
                        {
                            self.pantalla = 2;
                        }

                        if ui.button("Reiniciar").clicked() {
                            self.puntos.clear();
                            self.cerrado = 0;
                        }
                    });
                });
            });
        }
    }

    fn config_arch(&mut self, ui: &mut egui::Ui, cliente_tcp: &mut ClienteTcp) {
        let ancho = (ui.available_width() * 0.4).clamp(5.0, 200.0);
        let alto = (ui.available_height() * 0.1).clamp(1.0, 100.0);
        let tam = (ui.available_width() / 18.0).clamp(5.0, 64.0);
        let cor: Cor;

        let min_x = self
            .puntos
            .iter()
            .map(|p| p.x)
            .fold(f32::INFINITY, f32::min);

        let max_x = self
            .puntos
            .iter()
            .map(|p| p.x)
            .fold(f32::NEG_INFINITY, f32::max);

        let min_y = self
            .puntos
            .iter()
            .map(|p| p.y)
            .fold(f32::INFINITY, f32::min);

        let max_y = self
            .puntos
            .iter()
            .map(|p| p.y)
            .fold(f32::NEG_INFINITY, f32::max);

        let ancho_en = max_x - min_x;
        let alto_en = max_y - min_y;

        eprintln!("puntos: {:?}", self.puntos);
        eprintln!("ancho_real={}, alto_real={}, min_x={}, min_y={}, ancho_en={}, alto_en={}",
                  self.ancho_real, self.alto_real, min_x, min_y, ancho_en, alto_en);

        cor = Cor {
            x: (min_x * self.ancho_real) as i32,
            y: (min_y * self.alto_real) as i32,
            w: (ancho_en * self.ancho_real) as i32,
            h: (alto_en * self.alto_real) as i32,
        };

        eprintln!("cor = {:?}", cor);

        ui.columns(2, |columnas| {
            if let Some(textura) = &self.pre_arch {
                let ui = &mut columnas[0];
                let max = ui.available_width().min(ui.available_height()) - 30.0;
                ui.label(egui::RichText::new("Foto de referencia").size(25.0));
                ui.add(egui::Image::new(textura).fit_to_exact_size(egui::vec2(max, max)));
            }

            let ui = &mut columnas[1];

            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new("Color de la tabla").size(25.0));
                ui.add_space(5.0);

                ui.horizontal(|ui| {

                    let anchob = 120.0;
                    let espizq2 = (ui.available_width() - anchob) / 2.0;
                    if espizq2 > 0.0 {
                        ui.add_space(espizq2);
                    }

                    egui::ComboBox::from_id_salt("d")
                        .selected_text(self.color.texto())
                        .width(alto)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.color, Color::Black, "Black");
                            ui.selectable_value(&mut self.color, Color::White, "White");
                            ui.selectable_value(&mut self.color, Color::Blue, "Blue");
                            ui.selectable_value(&mut self.color, Color::Green, "Green");
                        });
                });

                ui.add_space(10.0);

                ui.add_sized(
                    [ancho, 20.0],
                    egui::text_edit::TextEdit::singleline(&mut self.text)
                );

                ui.add_space(3.0);
                ui.label(egui::RichText::new(
                    "Presione NUM, STR si el valor de arriba es numerico o texto")
                    .size(25.0)
                );

                ui.add_space(10.0);

                ui.horizontal(|ui| {

                    let anchoa = 200.0;
                    let espizq = (ui.available_width() - anchoa) / 2.0;
                    if espizq > 0.0 {
                        ui.add_space(espizq);
                    }

                    if ui
                        .add_sized(
                            [ancho, alto],
                            egui::Button::new(
                                egui::RichText::new(
                                    "NUM",
                                )
                                    .size(tam),
                            ),
                        )
                        .clicked()
                    {
                        self.tipes.push_str("NUM, ");
                    }
                    if ui.add_sized(
                        [ancho, alto],
                        egui::Button::new(
                            egui::RichText::new(
                                "STR",
                            )
                                .size(tam),
                        ),
                    )
                        .clicked()
                    {
                        self.tipes.push_str("STR, ");
                    }
                });

                if ui.add_sized(
                    [ancho, alto],
                    egui::Button::new(
                        egui::RichText::new(
                            "Reset",
                        )
                            .size(tam),
                    ),
                )
                    .clicked()
                {
                    self.tipes.clear();
                }

                ui.add_space(10.0);
                ui.label(&self.tipes);
            });
        });

        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.horizontal(|ui| {
                if ui
                    .add_sized([100.0, 35.0], egui::Button::new("Atrás"))
                    .clicked()
                {
                    self.pantalla = 1;
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_sized([100.0, 35.0], egui::Button::new("Sig."))
                        .clicked()
                    {
                        if let Some(msj) = &self.by_arch {
                            let datos = Datos {
                                color_table: self.color,
                                perimeter: cor,
                                colums: self.text.split(",").count(),
                                colum: self
                                    .text
                                    .split(',')
                                    .zip(self.tipes.split(','))
                                    .map(|(tex, tipe)| {
                                        let tex = tex.trim().to_string();
                                        let tipe = match tipe {
                                            "NUM" => Tipe::Num,
                                            _ => Tipe::Str,
                                        };
                                        (tex, tipe)
                                    })
                                    .collect(),
                            };
                            self.datos_devolver = self
                                .runtime
                                .block_on(cliente_tcp.plan(&msj, &datos, 2))
                                .unwrap();
                        }
                    }
                });
            });
        });
    }
}
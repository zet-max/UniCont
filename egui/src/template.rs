use crate::comunicacion::ClienteTcp;
use eframe::egui;
use egui_extras::{Column, TableBuilder};
use indexmap::IndexMap;
use rfd::FileDialog;
use serde::{Deserialize, Serialize};
// use serde::de::Unexpected::Option;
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
        }
    }
}

pub struct Template {
    arch: Option<std::path::PathBuf>,
    pre_arch: Option<egui::TextureHandle>,
    by_arch: Option<Vec<u8>>,
    pantalla: i8,
    puntos: Vec<egui::Pos2>,
    perimetros: Vec<Vec<egui::Pos2>>,
    specs: Vec<SpecsTabla>,
    tabla_act: usize,
    name_format: String,
    cerrado: i8,
    datos_cel: String,
    datos_mandar: Option<Plantillas>,
    scalar: f32,
    ancho_real: f32,
    alto_real: f32,
    celdas_edit: Vec<CeldaEdit>,
    siguiente_id: usize,
    roi_x: Vec<f32>,
    roi_y: Vec<f32>,
    selec: u8,
    datos: Vec<String>,
    pub items: Vec<String>,
    pub runtime: Runtime,
}

struct SpecsTabla {
    color: Color,
    name: String,
    colums: String,
    tipes: String,
    tipe: String,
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
    cabeseras: Vec<Cabesera>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Plantillas {
    pub formatos: IndexMap<String, IndexMap<String, Formato>>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Datos {
    color_table: Color,
    perimeter: Cor,
    name: String,
    colums: usize,
    colum: Vec<(String, Tipe)>,
    tipe: String,
}

#[allow(dead_code)]
struct CeldaEdit {
    id: usize,
    tabla_name: String,
    columna: String,
    tipe: Tipe,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Default for SpecsTabla {
    fn default() -> Self {
        Self {
            color: Color::Black,
            name: String::new(),
            colums: String::new(),
            tipes: String::new(),
            tipe: String::new(),
        }
    }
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
            perimetros: Vec::new(),
            specs: Vec::new(),
            tabla_act: 0,
            name_format: String::new(),
            cerrado: 0,
            datos_cel: String::new(),
            datos_mandar: None,
            scalar: 1.0,
            ancho_real: 0.0,
            alto_real: 0.0,
            celdas_edit: Vec::new(),
            siguiente_id: 0,
            roi_x: Vec::new(),
            roi_y: Vec::new(),
            selec: 0,
            datos: Vec::new(),
            runtime: Runtime::new().unwrap(),
        }
    }

    pub fn main(
        &mut self,
        ui: &mut egui::Ui,
        datos: Vec<String>,
        cliente_tcp: &mut ClienteTcp,
    ) -> bool {
        self.datos = datos;
        match self.pantalla {
            0 => self.lista_plan(ui, cliente_tcp),
            1 => self.arch_fn(ui),
            2 => self.config_arch(ui, cliente_tcp),
            3 => self.celdas_fn(ui, cliente_tcp),
            4 => {}
            _ => {}
        }

        if self.pantalla > 3 { true } else { false }
    }

    fn lista_plan(&mut self, ui: &mut egui::Ui, cliente: &mut ClienteTcp) {
        ui.label(egui::RichText::new("Seleccione la plantilla correspondiente").size(20.0));

        let mut a_eliminar: Option<usize> = None;
        let mut acction: Option<usize> = None;

        TableBuilder::new(ui)
            .id_salt("tabla_items")
            .striped(true)
            .column(Column::remainder())
            .column(Column::auto())
            .body(|body| {
                body.rows(24.0, self.datos.len(), |mut row| {
                    let i = row.index();

                    row.col(|ui| {
                        if ui
                            .add(egui::Button::new(&self.datos[i]).frame(false))
                            .clicked()
                        {
                            acction = Some(i);
                        }
                    });

                    row.col(|ui| {
                        if ui.button("X").clicked() {
                            a_eliminar = Some(i);
                        }
                    });
                });
            });

        if let Some(i) = acction {
            let name = &self.datos[i];

            self.runtime
                .block_on(cliente.enviar(name.as_bytes(), 5))
                .unwrap();

            self.pantalla = 5;
        }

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
            if self.pre_arch.is_none() {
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
            }

            if let Some(textura) = &self.pre_arch {
                let max_dis = ui.available_width().min(ui.available_height());
                let proporcion = self.alto_real / self.ancho_real;
                let ancho_m = max_dis * self.scalar;
                let alto_m = ancho_m * proporcion;

                ui.label(
                    egui::RichText::new(
                        "Clic para agregar puntos. Clic derecho para cerrar el perímetro.",
                    )
                    .size(18.0),
                );

                ui.add(egui::Slider::new(&mut self.scalar, 0.2..=1.0));
                ui.label(egui::RichText::new(format!(
                    "Tablas seleccionadas:\n {}",
                    self.selec
                )));

                let response = ui.add(
                    egui::Image::new(textura)
                        .fit_to_exact_size(egui::vec2(ancho_m, alto_m))
                        .sense(egui::Sense::click()),
                );

                let rect = response.rect;

                if response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        if self.cerrado == 0 {
                            let relativo = pos - rect.min.to_vec2();
                            let fraccion = egui::pos2(relativo.x / ancho_m, relativo.y / alto_m);
                            self.puntos.push(fraccion);
                        }
                    }
                }

                if response.secondary_clicked() && self.puntos.len() > 2 {
                    self.perimetros.push(self.puntos.clone());
                    self.specs.push(SpecsTabla::default());
                    self.puntos.clear();
                    self.selec = self.perimetros.len() as u8;
                }

                let painter = ui.painter_at(rect);

                for perim in &self.perimetros {
                    let abs: Vec<egui::Pos2> = perim
                        .iter()
                        .map(|p| egui::pos2(p.x * ancho_m, p.y * alto_m) + rect.min.to_vec2())
                        .collect();

                    if abs.len() > 1 {
                        painter.add(egui::Shape::line(
                            abs.clone(),
                            egui::Stroke::new(2.0, egui::Color32::GREEN),
                        ));
                        if let (Some(&primero), Some(&ultimo)) = (abs.first(), abs.last()) {
                            painter.line_segment(
                                [ultimo, primero],
                                egui::Stroke::new(2.0, egui::Color32::GREEN),
                            );
                        }
                    }
                }

                let puntos_abs: Vec<egui::Pos2> = self
                    .puntos
                    .iter()
                    .map(|p| egui::pos2(p.x * ancho_m, p.y * alto_m) + rect.min.to_vec2())
                    .collect();

                if puntos_abs.len() > 1 {
                    painter.add(egui::Shape::line(
                        puntos_abs.clone(),
                        egui::Stroke::new(2.0, egui::Color32::RED),
                    ));
                }

                if self.cerrado == 1 {
                    if let (Some(&primero), Some(&ultimo)) = (puntos_abs.first(), puntos_abs.last())
                    {
                        painter.line_segment(
                            [ultimo, primero],
                            egui::Stroke::new(2.0, egui::Color32::RED),
                        );
                    }
                }

                for (i, p) in puntos_abs.iter().enumerate() {
                    let punto_id = ui.id().with(("Punto_drag", i));
                    let rect_punto = egui::Rect::from_center_size(*p, egui::vec2(16.0, 16.0));
                    let response = ui.interact(rect_punto, punto_id, egui::Sense::drag());

                    if response.dragged() {
                        let nuevo_abs = *p + response.drag_delta();
                        let nuevo_rel = nuevo_abs - rect.min.to_vec2();
                        self.puntos[i] = egui::pos2(nuevo_rel.x / ancho_m, nuevo_rel.y / alto_m);
                    }

                    painter.circle_filled(*p, 6.0, egui::Color32::YELLOW);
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
        ui.columns(2, |columnas| {
            if let Some(textura) = &self.pre_arch {
                let ui = &mut columnas[0];
                let max = ui.available_width().min(ui.available_height()) - 30.0;
                ui.label(egui::RichText::new("Foto de referencia").size(25.0));
                ui.add(egui::Image::new(textura).fit_to_exact_size(egui::vec2(max, max)));
            }

            let ui = &mut columnas[1];

            if self.tabla_act < self.specs.len() {
                ui.label(format!(
                    "Configurando tabla{} de {}",
                    self.tabla_act + 1,
                    self.specs.len() + 1,
                ));
            } else {
                ui.label("Nombre del formato (tine todas las tablas");
                ui.text_edit_singleline(&mut self.name_format);
            }

            if self.tabla_act < self.specs.len() {
                ui.horizontal(|ui| {
                    if ui.button("< Anterior").clicked() && self.tabla_act > 0
                    {
                        self.tabla_act -= 1;
                    }
                    if ui.button("Siguiente >").clicked()
                        && self.tabla_act < self.specs.len()
                        && !self.specs[self.tabla_act].colums.trim().is_empty()
                    {
                        self.tabla_act += 1;
                    }
                });
            }

            if self.tabla_act < self.specs.len() {
                let spec = &mut self.specs[self.tabla_act];

                ui.label("Color de la tabla");
                egui::ComboBox::from_id_salt("d")
                    .selected_text(spec.color.texto())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut spec.color, Color::Black, "Black");
                        ui.selectable_value(&mut spec.color, Color::White, "White");
                        ui.selectable_value(&mut spec.color, Color::Blue, "Blue");
                        ui.selectable_value(&mut spec.color, Color::Green, "Green");
                    });

                ui.add_space(10.0);

                ui.label("Nombre de la tabla");
                ui.text_edit_singleline(&mut spec.name);

                ui.add_space(10.0);

                egui::ComboBox::from_id_salt("B")
                    .selected_text(spec.tipe.clone())
                    .show_ui(ui, |ui|{
                        ui.selectable_value(&mut spec.tipe, "Horizontal".to_string(), "Horizontal");
                        ui.selectable_value(&mut spec.tipe, "Vertical".to_string(), "Vertical");
                    });

                ui.add_space(10.0);

                ui.label("Columnas (separadas por coma)");
                ui.text_edit_singleline(&mut spec.colums);

                ui.add_space(10.0);

                ui.label(&spec.tipes);

                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    if ui.button("NUM").clicked() {
                        spec.tipes.push_str("NUM, ");
                    }
                    if ui.button("STR").clicked() {
                        spec.tipes.push_str("STR, ");
                    }
                    if ui.button("Reset").clicked() {
                        spec.tipes.clear();
                    }
                });
            }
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
                    let es_ultima = self.tabla_act == self.specs.len();
                    if es_ultima
                        && ui
                            .add_sized([100.0, 35.0], egui::Button::new("Sig."))
                            .clicked()
                    {
                        self.roi_x.clear();
                        self.roi_y.clear();

                        let datos_multi: Vec<Datos> = self
                            .perimetros
                            .iter()
                            .zip(self.specs.iter())
                            .map(|(perim, spec)| {
                                let min_x = perim.iter().map(|p| p.x).fold(f32::INFINITY, f32::min);
                                let max_x =
                                    perim.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max);
                                let min_y = perim.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
                                let max_y =
                                    perim.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);

                                let cor = Cor {
                                    x: (min_x * self.ancho_real) as i32,
                                    y: (min_y * self.alto_real) as i32,
                                    w: ((max_x - min_x) * self.ancho_real) as i32,
                                    h: ((max_y - min_y) * self.alto_real) as i32,
                                };

                                Datos {
                                    color_table: spec.color,
                                    perimeter: cor,
                                    name: spec.name.clone(),
                                    colums: spec.colums.split(",").count(),
                                    tipe: spec.tipe.clone(),
                                    colum: spec
                                        .colums
                                        .split(',')
                                        .zip(spec.tipes.split(','))
                                        .map(|(tex, tipe)| {
                                            let tex = tex.trim().to_string();
                                            let tipe = match tipe.trim() {
                                                "NUM" => Tipe::Num,
                                                _ => Tipe::Str,
                                            };
                                            (tex, tipe)
                                        })
                                        .collect(),
                                }
                            })
                            .collect();

                        let mut roi_name: std::collections::HashMap<String, (f32, f32)> =
                            Default::default();
                        for datos in &datos_multi {
                            roi_name.insert(
                                datos.name.clone(),
                                (datos.perimeter.x as f32, datos.perimeter.y as f32),
                            );
                        }

                        if let Some(msj) = &self.by_arch {
                            self.datos_cel = self
                                .runtime
                                .block_on(cliente_tcp.plan_multi(&msj, &datos_multi, 2))
                                .unwrap();

                            if let Ok(plantillas) =
                                serde_json::from_str::<Plantillas>(&self.datos_cel)
                            {
                                self.celdas_edit.clear();

                                for (_, tablas) in &plantillas.formatos {
                                    for (name_table, formato) in tablas {
                                        let (rx, ry) =
                                            roi_name.get(name_table).copied().unwrap_or((0.0, 0.0));

                                        for cabesera in &formato.cabeseras {
                                            for celda in &cabesera.celdas {
                                                self.celdas_edit.push(CeldaEdit {
                                                    id: self.siguiente_id,
                                                    tabla_name: name_table.clone(),
                                                    columna: cabesera.columna.clone(),
                                                    tipe: cabesera.tipo,
                                                    x: (celda.x as f32 + rx) / self.ancho_real,
                                                    y: (celda.y as f32 + ry) / self.alto_real,
                                                    w: celda.w as f32 / self.ancho_real,
                                                    h: celda.h as f32 / self.alto_real,
                                                });
                                                self.siguiente_id += 1;
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        self.pantalla = 3;
                    }
                });
            });
        });
    }

    fn celdas_fn(&mut self, ui: &mut egui::Ui, cliente_tcp: &mut ClienteTcp) {
        ui.heading("Ajusta las celdas");

        let Some(textura) = &self.pre_arch else {
            return;
        };

        let max_dis = ui.available_width().min(ui.available_height());
        let proporcion = self.alto_real / self.ancho_real;
        let ancho_m = max_dis * self.scalar;
        let alto_m = ancho_m * proporcion;

        let response =
            ui.add(egui::Image::new(textura).fit_to_exact_size(egui::vec2(ancho_m, alto_m)));
        let rect = response.rect;
        let painter = ui.painter_at(rect);

        let mut id_elim: Option<usize> = None;

        for celda in &mut self.celdas_edit {
            let rect_celda = egui::Rect::from_min_size(
                rect.min + egui::vec2(celda.x * ancho_m, celda.y * alto_m),
                egui::vec2(celda.w * ancho_m, celda.h * alto_m),
            );

            let resp_mover = ui.interact(
                rect_celda,
                ui.id().with(("Celda_mover", celda.id)),
                egui::Sense::click_and_drag(),
            );
            if resp_mover.dragged() {
                celda.x += resp_mover.drag_delta().x / ancho_m;
                celda.y += resp_mover.drag_delta().y / alto_m;
            }

            let manija_size = 10.0;
            let manija_rect =
                egui::Rect::from_center_size(rect_celda.max, egui::vec2(manija_size, manija_size));
            let resp_manija = ui.interact(
                manija_rect,
                ui.id().with(("celda_resize", celda.id)),
                egui::Sense::drag(),
            );
            if resp_manija.dragged() {
                celda.w += resp_manija.drag_delta().x / ancho_m;
                celda.h += resp_manija.drag_delta().y / alto_m;
                celda.w = celda.w.max(0.01);
                celda.h = celda.h.max(0.01);
            }

            painter.rect_stroke(
                rect_celda,
                0.0,
                egui::Stroke::new(2.0, egui::Color32::LIGHT_GREEN),
                egui::StrokeKind::Inside,
            );
            painter.rect_filled(manija_rect, 0.0, egui::Color32::LIGHT_GREEN);

            if resp_mover.secondary_clicked() {
                id_elim = Some(celda.id);
            }
        }

        if let Some(id) = id_elim {
            self.celdas_edit.retain(|c| c.id != id);
        }

        ui.add_space(10.0);
        if ui.button("+ Agregar celda").clicked() {
            self.celdas_edit.push(CeldaEdit {
                id: self.siguiente_id,
                tabla_name: self.specs[self.tabla_act].name.clone(),
                columna: "nueva".to_string(),
                tipe: Tipe::Str,
                x: 0.4,
                y: 0.4,
                w: 0.1,
                h: 0.05,
            });
            self.siguiente_id += 1
        }
        ui.label(
            "Click derecho sobre una celda para eliminarla.\
             Arrastra de la esqina para cambiar el tamano",
        );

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
                        .add_sized([100.0, 35.0], egui::Button::new("Terminar"))
                        .clicked()
                    {
                        let mut por_tabla: IndexMap<String, IndexMap<String, (Tipe, Vec<Celda>)>> =
                            IndexMap::new();

                        for c in &self.celdas_edit {
                            let celda_real = Celda {
                                x: (c.x * self.ancho_real) as i32,
                                y: (c.y * self.alto_real) as i32,
                                w: (c.w * self.ancho_real) as i32,
                                h: (c.h * self.alto_real) as i32,
                            };
                            por_tabla
                                .entry(c.tabla_name.clone())
                                .or_default()
                                .entry(c.columna.clone())
                                .or_insert_with(|| (c.tipe, Vec::new()))
                                .1
                                .push(celda_real);
                        }

                        let mut tablas = IndexMap::new();
                        for (nombre_tabla, columnas) in por_tabla {
                            let cabeseras: Vec<Cabesera> = columnas
                                .into_iter()
                                .map(|(nombre, (tipo, celdas))| Cabesera {
                                    columna: nombre,
                                    tipo,
                                    celdas,
                                })
                                .collect();

                            tablas.insert(nombre_tabla, Formato { cabeseras });
                        }

                        let mut formatos_finl = IndexMap::new();
                        formatos_finl.insert(self.name_format.clone(), tablas);
                        
                        self.datos_mandar = Some(Plantillas {
                            formatos: formatos_finl,
                        });

                        if let Some(plantilla) = &self.datos_mandar {
                            let datos = self
                                .runtime
                                .block_on(cliente_tcp.plan_final(&plantilla, 4))
                                .unwrap();
                            self.datos = datos;
                        }
                        self.pantalla = 0;
                    }
                });
            });
        });
    }
}

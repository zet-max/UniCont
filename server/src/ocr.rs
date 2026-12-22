use crate::{Color, Datos, Tipe};
use image::{DynamicImage, GenericImageView, Rgba, RgbaImage, imageops::FilterType};
use indexmap::IndexMap;
use ndarray::Array4;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs;
use tract_onnx::prelude::*;

const CLASES: [&str; 37] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "a", "b", "c", "d", "e", "f", "g", "h", "i",
    "j", "k", "l", "m", "n", "n_", "o", "p", "q", "r", "s", "t", "u", "v", "w", "x", "y", "z",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Celda {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Columna {
    pub columna: String,
    pub tipo: Tipe,
    pub celdas: Vec<Celda>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Formato {
    pub cabeseras: Vec<Columna>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JsonFinal {
    pub formatos: IndexMap<String, IndexMap<String, Formato>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ClasePixel {
    Blanco,
    Negro,
    Rojo,
    Azul,
}

#[derive()]
struct Componente {
    min_x: u32,
    min_y: u32,
    w: u32,
    h: u32,
    area: u32,
}

fn com_conexas(mask: &[bool], w: u32, h: u32) -> Vec<Componente> {
    let mut visitado = vec![false; (w * h) as usize];
    let mut comps = Vec::new();

    for y0 in 0..h {
        for x0 in 0..w {
            let idx0 = (y0 * w + x0) as usize;
            if !mask[idx0] || visitado[idx0] {
                continue;
            }

            let mut cola = VecDeque::new();
            cola.push_back((x0, y0));
            visitado[idx0] = true;

            let (mut min_x, mut max_x) = (x0, x0);
            let (mut min_y, mut max_y) = (y0, y0);
            let mut area = 0u32;

            while let Some((x, y)) = cola.pop_front() {
                area += 1;
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);

                for (nx, ny) in [
                    (x.saturating_sub(1), y),
                    ((x + 1).min(w - 1), y),
                    (x, y.saturating_sub(1)),
                    (x, (y + 1).min(h - 1)),
                ] {
                    let nidx = (ny * w + nx) as usize;
                    if mask[nidx] && !visitado[nidx] {
                        visitado[nidx] = true;
                        cola.push_back((nx, ny));
                    }
                }
            }

            comps.push(Componente {
                min_x,
                min_y,
                w: max_x - min_x + 1,
                h: max_y - min_y + 1,
                area,
            });
        }
    }

    comps
}

fn cla_pixel(rgba: Rgba<u8>) -> ClasePixel {
    let [r, g, b, a] = rgba.0;

    let amarillento = r > 180 && g > 170 && b < 120;
    if a < 20 || amarillento {
        return ClasePixel::Blanco;
    }

    if r <= 70 && g <= 70 && b <= 70 {
        return ClasePixel::Negro;
    }

    if r >= 150 && g <= 80 && b <= 80 {
        return ClasePixel::Rojo;
    }

    if b >= 140 && r <= 90 && g <= 110 {
        return ClasePixel::Azul;
    }

    ClasePixel::Blanco
}

fn conincide(rgba: Rgba<u8>, color: &Color) -> bool {
    let [r, g, b, a] = rgba.0;
    if a < 20 {
        return matches!(color, Color::White);
    }
    match color {
        Color::Black => r <= 70 && g <= 70 && b <= 70,
        Color::White => r >= 200 && g >= 200 && b >= 200,
        Color::Blue => b >= 100 && r <= 80 && g <= 80,
        Color::Green => g >= 100 && r <= 80 && b <= 80,
    }
}

fn regla_color(img: &RgbaImage) -> Vec<ClasePixel> {
    let (w, h) = img.dimensions();
    let mut base = vec![ClasePixel::Blanco; (w * h) as usize];

    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) as usize;
            base[idx] = cla_pixel(*img.get_pixel(x, y));
        }
    }

    let mut out = base.clone();
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) as usize;
            match base[idx] {
                ClasePixel::Negro => out[idx] = ClasePixel::Negro,
                ClasePixel::Azul => out[idx] = ClasePixel::Azul,
                ClasePixel::Blanco => out[idx] = ClasePixel::Blanco,
                ClasePixel::Rojo => {
                    let hay_negro_izq = (0..x).rev().any(|px| base[(y * w + px) as usize] == ClasePixel::Negro);
                    let hay_negro_der = ((x + 1)..w).any(|px| base[(y * w + px) as usize] == ClasePixel::Negro);
                    out[idx] = if hay_negro_izq && hay_negro_der {
                        ClasePixel::Negro
                    } else {
                        ClasePixel::Blanco
                    };
                }
            }
        }
    }

    out
}

fn cerrar_mas(mask: &[bool], w: u32, h: u32, radio: i32) -> Vec<bool> {
    let mut dilatada = vec![false; (w * h) as usize];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let mut hit = false;
            'k: for dy in -radio..=radio {
                let ny = y + dy;
                if ny < 0 || ny >= h as i32 {
                    continue;
                }
                for dx in -radio..=radio {
                    let nx = x + dx;
                    if nx < 0 || nx >= w as i32 {
                        continue;
                    }
                    if mask[(ny as u32 * w + nx as u32) as usize] {
                        hit = true;
                        break 'k;
                    }
                }
            }
            dilatada[(y as u32 * w + x as u32) as usize] = hit;
        }
    }

    let mut cerrada = vec![false; (w * h) as usize];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let mut all = true;
            'e: for dy in -radio..=radio {
                let ny = y + dy;
                if ny < 0 || ny >= h as i32 {
                    all = false;
                    break;
                }
                for dx in -radio..=radio {
                    let nx = x + dx;
                    if nx < 0 || nx >= w as i32 {
                        all = false;
                        break;
                    }
                    if !dilatada[(ny as u32 * w + nx as u32) as usize] {
                        all = false;
                        break 'e;
                    }
                }
            }
            cerrada[(y as u32 * w + x as u32) as usize] = all;
        }
    }

    cerrada
}

fn celdas_roi(roi_img: &RgbaImage, color_tabla: &Color) -> Vec<Celda> {
    let (w, h) = roi_img.dimensions();
    if w == 0 || h == 0 {
        return Vec::new();
    }

    let reglas = regla_color(roi_img);
    let mut mask = vec![false; (w * h) as usize];

    for y in 0..h {
        for x in 0..w {
            let px = *roi_img.get_pixel(x, y);
            let idx = (y * w + x) as usize;
            let clase = reglas[idx];
            mask[idx] = clase == ClasePixel::Azul || conincide(px, color_tabla);
        }
    }

    let cerrada = cerrar_mas(&mask, w, h, 2);
    let mut celdas = Vec::new();

    for c in com_conexas(&cerrada, w, h) {
        let box_area = (c.w * c.h).max(1) as f32;
        let fill_ratio = c.area as f32 / box_area;

        if c.w > 30 && c.w < 500 && c.h > 20 && c.h < 150 && fill_ratio > 0.45 {
            celdas.push(Celda {
                x: c.min_x as i32,
                y: c.min_y as i32,
                w: c.w as i32,
                h: c.h as i32,
            });
        }
    }

    celdas
}

pub fn detectar(
    bytes: &[u8],
    colums: usize,
    datos: &Datos,
    names_colums: &[&str],
    tipes_colums: &[Tipe],
) -> Result<String, String> {
    let imagen_or = image::load_from_memory(bytes)
        .map_err(|e| format!("No se pudo cargar la imagen: {e}"))?
        .to_rgba8();

    let (img_w, img_h) = imagen_or.dimensions();
    if img_w == 0 || img_h == 0 {
        return Ok(String::new());
    }

    let x = (datos.perimeter.x.max(0) as u32).min(img_w - 1);
    let y = (datos.perimeter.y.max(0) as u32).min(img_h - 1);
    let w = (datos.perimeter.w.max(1) as u32).min(img_w - x).max(1);
    let h = (datos.perimeter.h.max(1) as u32).min(img_h - y).max(1);

    let roi_img = imagen_or.view(x, y, w, h).to_image();
    let mut celdas_detectadas = celdas_roi(&roi_img, &datos.color_table);

    celdas_detectadas.sort_by_key(|c| c.y);

    let mut filas: Vec<Vec<Celda>> = Vec::new();
    let mut fila_actual: Vec<Celda> = Vec::new();

    for celda in celdas_detectadas {
        if fila_actual.is_empty() {
            fila_actual.push(celda);
        } else {
            let y_ref = fila_actual[0].y;
            if (celda.y - y_ref).abs() < 10 {
                fila_actual.push(celda);
            } else {
                filas.push(fila_actual);
                fila_actual = vec![celda];
            }
        }
    }
    if !fila_actual.is_empty() {
        filas.push(fila_actual);
    }

    for fila in filas.iter_mut() {
        fila.sort_by_key(|c| c.x);
    }

    let primera_fila_datos = match filas.iter().find(|f| f.len() == colums) {
        Some(f) => f.clone(),
        None => {
            eprintln!("No se encontró ninguna fila con {} columnas", colums);
            return Ok(String::from("{}"));
        }
    };

    let celdas_cabe: Vec<Celda> = primera_fila_datos
        .iter()
        .map(|c| Celda {
            x: c.x,
            y: (c.y - c.h).max(0),
            w: c.w,
            h: c.h,
        })
        .collect();

    let celdas_datos: Vec<Celda> = filas.into_iter().filter(|f| f.len() == colums).flatten().collect();

    let mut cabeseras = Vec::new();
    for i in 0..colums.min(celdas_cabe.len()) {
        let c_cabe = &celdas_cabe[i];
        let cel_in_colum: Vec<Celda> = celdas_datos
            .iter()
            .filter(|c_datos| (c_datos.x - c_cabe.x).abs() < 10)
            .cloned()
            .collect();

        cabeseras.push(Columna {
            columna: names_colums[i].to_string(),
            tipo: tipes_colums[i],
            celdas: cel_in_colum,
        });
    }

    let mut cabeseras_map = IndexMap::new();
    cabeseras_map.insert(datos.name.clone(), Formato { cabeseras });

    let mut formatos = IndexMap::new();
    formatos.insert(datos.name.clone(), cabeseras_map);

    let json_final = JsonFinal { formatos };
    serde_json::to_string_pretty(&json_final).map_err(|e| format!("Error al serializar JSON: {e}"))
}

pub fn guardar_json_usuario(name_user: &str, contenido: JsonFinal) -> std::io::Result<()> {
    let nombre_arch = format!("{name_user}.json");

    let mut json_final: JsonFinal = match fs::read_to_string(&nombre_arch) {
        Ok(texto) => serde_json::from_str(&texto).unwrap_or(JsonFinal {
            formatos: IndexMap::new(),
        }),
        Err(_) => JsonFinal {
            formatos: IndexMap::new(),
        },
    };

    for (name, format) in contenido.formatos {
        json_final.formatos.insert(name, format);
    }

    let texto = serde_json::to_string_pretty(&json_final)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    fs::write(&nombre_arch, texto)
}

type ModeloOnnx = TypedRunnableModel<TypedModel>;

pub fn cargar_modelo(ruta_onnx: &str) -> TractResult<ModeloOnnx> {
    let model = onnx()
        .model_for_path(ruta_onnx)?
        .with_input_fact(0, InferenceFact::dt_shape(f32::datum_type(), vec![1, 1, 64, 64]))?
        .into_optimized()?
        .into_runnable()?;
    Ok(model)
}

fn segmentar_celda(celda: &RgbaImage) -> Vec<RgbaImage> {
    let recorte_at = 6u32;
    let (w, h) = celda.dimensions();
    if w <= recorte_at * 2 || h <= recorte_at * 2 {
        return Vec::new();
    }

    let interior = celda
        .view(recorte_at, recorte_at, w - recorte_at * 2, h - recorte_at * 2)
        .to_image();
    let (iw, ih) = interior.dimensions();
    let area_interior = (iw * ih) as f32;

    let mut mask = vec![false; (iw * ih) as usize];
    for y in 0..ih {
        for x in 0..iw {
            let [r, g, b, _] = interior.get_pixel(x, y).0;
            let gris = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) as u8;
            mask[(y * iw + x) as usize] = gris < 127;
        }
    }

    let mut cajas: Vec<(u32, u32, u32, u32)> = com_conexas(&mask, iw, ih)
        .into_iter()
        .filter(|c| c.w > 3 && c.h > 8 && (c.area as f32) < area_interior * 0.8)
        .map(|c| (c.min_x + recorte_at, c.min_y + recorte_at, c.w, c.h))
        .collect();

    cajas.sort_by_key(|c| c.0);

    let margen = 3u32;
    cajas
        .into_iter()
        .map(|(bx, by, bw, bh)| {
            let x = bx.saturating_sub(margen).min(w - 1);
            let y = by.saturating_sub(margen).min(h - 1);
            let cw = (bw + margen * 2).min(w - x).max(1);
            let ch = (bh + margen * 2).min(h - y).max(1);
            celda.view(x, y, cw, ch).to_image()
        })
        .collect()
}
fn foto_model(recorte: &RgbaImage) -> Array4<f32> {
    let gris = DynamicImage::ImageRgba8(recorte.clone()).to_luma8();
    let redim = image::imageops::resize(&gris, 64, 64, FilterType::Triangle);

    let mut entrada = Array4::<f32>::zeros((1, 1, 64, 64));
    for y in 0..64 {
        for x in 0..64 {
            let pixel = redim.get_pixel(x, y).0[0];
            entrada[[0, 0, y as usize, x as usize]] = pixel as f32 / 255.0;
        }
    }
    entrada
}

fn predecir_caracter(model: &ModeloOnnx, entrada: Array4<f32>) -> TractResult<Vec<f32>> {
    let tensor_entrada: Tensor = entrada.into_tensor();
    let resultado = model.run(tvec!(tensor_entrada.into()))?;
    let salida = resultado[0].to_array_view::<f32>()?;
    Ok(salida.iter().copied().collect())
}

fn inter_predic(probabilidades: &[f32], tipo: &str) -> String {
    let (inicio, fin) = if tipo == "NUM" { (0, 10) } else { (10, 37) };
    let mut mejor_indice = inicio;
    let mut mejor_valor = probabilidades[inicio];

    for (i, &val) in probabilidades.iter().enumerate().take(fin).skip(inicio + 1) {
        if val > mejor_valor {
            mejor_valor = val;
            mejor_indice = i;
        }
    }
    CLASES[mejor_indice].to_string()
}

fn clasificar_recorte(model: &ModeloOnnx, recorte: &RgbaImage, tipo: &str) -> String {
    let entrada = foto_model(recorte);
    let probabilidades = predecir_caracter(model, entrada).expect("fallo en la inferencia del modelo");
    inter_predic(&probabilidades, tipo)
}

fn le_celda(modelo: &ModeloOnnx, celda: &RgbaImage, tipo: &str) -> String {
    let caracteres = segmentar_celda(celda);
    let mut resultado = String::new();
    for carac_img in &caracteres {
        resultado.push_str(&clasificar_recorte(modelo, carac_img, tipo));
    }
    resultado
}

pub fn todas_celdas(
    modelo: &ModeloOnnx,
    recortes: &IndexMap<String, Vec<RgbaImage>>,
    tipos: &IndexMap<String, String>,
) -> IndexMap<String, Vec<String>> {
    let mut resultado = IndexMap::new();
    for (columna, celdas) in recortes {
        let tipo = tipos.get(columna).map(|s| s.as_str()).unwrap_or("STR");
        let textos = celdas.iter().map(|c| le_celda(modelo, c, tipo)).collect();
        resultado.insert(columna.clone(), textos);
    }
    resultado
}

// pub fn recortes(
//     bytes: &[u8],
//     ruta_json: &str
// ) -> opencv::Result<(HashMap<String, Vec<Mat>>, HashMap<String, Tipe>)> {
//     let contenido = fs::read_to_string(ruta_json).expect("no se pudo leer el json");
//     let datos: JsonFinal = serde_json::from_str(&contenido).expect("json invalido");
//
//     let imagen = imgcodecs::imdecode(&bytes, imgcodecs::IMREAD_COLOR)?;
//     if imagen.empty() {
//         eprintln!("Error: no se pudo cargar la imagen");
//         return Ok((HashMap::new(), HashMap::new()));
//     }
//
//     let formato = &datos.formatos[0];
//
//     let mut rec_of_colum: HashMap<String, Vec<Mat>> = HashMap::new();
//
//     for cabe in &formato.cabeseras {
//         let mut lista = Vec::new();
//
//         for celda in &cabe.celdas {
//             let rect = Rect::new(celda.x, celda.y, celda.w, celda.h);
//             let vista = Mat::roi(&imagen, rect)?;
//             let recorte: Mat = vista.clone_pointee();
//             lista.push(recorte);
//         }
//
//         rec_of_colum.insert(cabe.columna.clone(), lista);
//     }
//
//     let mut tipos = HashMap::new();
//     for cabe in &formato.cabeseras {
//         tipos.insert(cabe.columna.clone(), cabe.tipo.clone());
//     }
//
//     Ok((rec_of_colum, tipos))
// }
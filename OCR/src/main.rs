// use ndarray::Array4;
// use opencv::core::{BORDER_CONSTANT, Mat, Point, Rect, Scalar, Size, Vector, in_range};
// use opencv::imgcodecs;
// use opencv::imgproc::{
//     self, CHAIN_APPROX_SIMPLE, MORPH_CLOSE, MORPH_RECT, RETR_TREE, get_structuring_element,
//     morphology_default_border_value, morphology_ex,
// };
// use opencv::prelude::*;
// use serde::{Deserialize, Serialize};
// use std::collections::HashMap;
// use std::fs;
// use tract_onnx::prelude::*;
// // use std::io::Write;
//
// const CLASES: [&str; 37] = [
//     "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "a", "b", "c", "d", "e", "f", "g", "h", "i",
//     "j", "k", "l", "m", "n", "n_", "o", "p", "q", "r", "s", "t", "u", "v", "w", "x", "y", "z",
// ];
//
// #[derive(Debug, Clone, Serialize, Deserialize)]
// struct Celda {
//     x: i32,
//     y: i32,
//     w: i32,
//     h: i32,
// }
//
// #[derive(Debug, Serialize, Deserialize)]
// struct Columna {
//     columna: String,
//     tipo: String,
//     celdas: Vec<Celda>,
// }
//
// #[derive(Debug, Serialize, Deserialize)]
// struct Formato {
//     name: String,
//     cabeseras: Vec<Columna>,
// }
//
// #[derive(Debug, Serialize, Deserialize)]
// struct JsonFinal {
//     formatos: Vec<Formato>,
// }
//
// fn detectar_celdas_en_foto(
//     bytes: &[u8],
//     colums: usize,
// ) -> opencv::Result<(Vec<Celda>, Vec<Celda>)> {
//     let imagen = imgcodecs::imdecode(&bytes, imgcodecs::IMREAD_COLOR)?;
//     if imagen.empty() {
//         eprintln!("No se pudo cargar la imagen de la plantilla.");
//         return Ok((Vec::new(), Vec::new()));
//     }
//
//     let color_min = Scalar::new(0.0, 0.0, 0.0, 0.0);
//     let color_max = Scalar::new(70.0, 70.0, 70.0, 0.0);
//
//     let mut mascara = Mat::default();
//     in_range(&imagen, &color_min, &color_max, &mut mascara)?;
//
//     let kernel = get_structuring_element(MORPH_RECT, Size::new(15, 15), Point::new(-1, -1))?;
//     let mut mascara_dilatada = Mat::default();
//     morphology_ex(
//         &mascara,
//         &mut mascara_dilatada,
//         MORPH_CLOSE,
//         &kernel,
//         Point::new(-1, -1),
//         2,
//         BORDER_CONSTANT,
//         morphology_default_border_value()?,
//     )?;
//
//     imgcodecs::imwrite("debug_imeg.png", &mascara_dilatada, &Vector::new())?;
//
//     let mut contornos: Vector<Vector<Point>> = Vector::new();
//     imgproc::find_contours(
//         &mascara_dilatada,
//         &mut contornos,
//         RETR_TREE,
//         CHAIN_APPROX_SIMPLE,
//         Point::new(0, 0),
//     )?;
//
//     eprintln!("Total de contornos: {}", contornos.len());
//     for (i, c) in contornos.iter().enumerate() {
//         let rect = imgproc::bounding_rect(&c)?;
//         eprintln!(
//             "Contorno#{}: x={}, y={}, w={}, h={}",
//             i, rect.x, rect.y, rect.width, rect.height
//         );
//     }
//
//     let mut celdas_detectadas = Vec::new();
//
//     for contorno in &contornos {
//         let perimetro = imgproc::arc_length(&contorno, true)?;
//         let mut aproximacion: Vector<Point> = Vector::new();
//         imgproc::approx_poly_dp(&contorno, &mut aproximacion, 0.02 * perimetro, true)?;
//
//         if aproximacion.len() == 4 {
//             let rect: Rect = imgproc::bounding_rect(&aproximacion)?;
//             let (x, y, w, h) = (rect.x, rect.y, rect.width, rect.height);
//
//             if w > 30 && w < 500 && h > 20 && h < 150 {
//                 celdas_detectadas.push(Celda { x, y, w, h });
//             }
//         }
//     }
//
//     // --- Ordenamiento por bandas (Etapa 4) ---
//     celdas_detectadas.sort_by_key(|c| c.y);
//
//     let mut filas: Vec<Vec<Celda>> = Vec::new();
//     let mut fila_actual: Vec<Celda> = Vec::new();
//
//     for celda in celdas_detectadas {
//         if fila_actual.is_empty() {
//             fila_actual.push(celda);
//         } else {
//             let y_ref = fila_actual[0].y;
//             if (celda.y - y_ref).abs() < 10 {
//                 fila_actual.push(celda);
//             } else {
//                 filas.push(fila_actual);
//                 fila_actual = vec![celda];
//             }
//         }
//     }
//     if !fila_actual.is_empty() {
//         filas.push(fila_actual);
//     }
//
//     for fila in filas.iter_mut() {
//         fila.sort_by_key(|c| c.x);
//     }
//
//     let primera_fila_datos = filas
//         .iter()
//         .find(|f| f.len() == colums)
//         .expect("No se encontro ningna fila con el numero esperado de columnas")
//         .clone();
//
//     let celdas_cabe: Vec<Celda> = primera_fila_datos
//         .iter()
//         .map(|c| Celda {
//             x: c.x,
//             y: c.y - c.h,
//             w: c.w,
//             h: c.h,
//         })
//         .collect();
//
//     let celdas_datos: Vec<Celda> = filas
//         .into_iter()
//         .filter(|f| f.len() == colums)
//         .flatten()
//         .collect();
//
//     eprintln!("--- Encabezado reconstruido ---");
//     for (i, c) in celdas_cabe.iter().enumerate() {
//         eprintln!("Cabecera{}, x={}, y={}, w={}, h={}", i, c.x, c.y, c.w, c.h);
//     }
//     eprintln!("--- Celdas de datos ---");
//     for (i, c) in celdas_datos.iter().enumerate() {
//         eprintln!("Celda{}, x={}, y={}, w={}, h={}", i, c.x, c.y, c.w, c.h);
//     }
//
//     Ok((celdas_cabe, celdas_datos))
// }
//
// fn guardar_json_usuario(
//     name_user: &str,
//     bytes: &[u8],
//     datos:
//     names_colums: &[&str],
//     tipes_colums: &[&str],
//     colums: usize,
// ) -> opencv::Result<()> {
//     let (celdas_cabe, celdas_datos) = detectar_celdas_en_foto(&bytes, colums)?;
//
//     let mut cabeseras = Vec::new();
//
//     for i in 0..colums.min(celdas_cabe.len()) {
//         let c_cabe = &celdas_cabe[i];
//
//         let mut cel_in_colum = Vec::new();
//         for c_datos in &celdas_datos {
//             if (c_datos.x - c_cabe.x).abs() < 10 {
//                 cel_in_colum.push(c_datos.clone());
//             }
//         }
//
//         cabeseras.push(Columna {
//             columna: names_colums[i].to_string(),
//             tipo: tipes_colums[i].to_string(),
//             celdas: cel_in_colum,
//         });
//     }
//
//     let json_final = JsonFinal {
//         formatos: vec![Formato {
//             name: name_user.to_string(),
//             cabeseras,
//         }],
//     };
//
//     let nombre_arch = format!("{}.json", name_user);
//     let contenido = serde_json::to_string_pretty(&json_final).expect("error al serializar el json");
//     fs::write(&nombre_arch, contenido).expect("no se pudo escribir el archivo json");
//
//     println!("\nProceso completado, json guardado en: {}", nombre_arch);
//
//     Ok(())
// }
//
// fn recortes(
//     bytes: &[u8],
//     ruta_json: &str
// ) -> opencv::Result<(HashMap<String, Vec<Mat>>, HashMap<String, String>)> {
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
//
// // fn guardar_recortes_y_crear_indice(
// //     recortes_por_columna: HashMap<String, Vec<Mat>>,
// //     carpeta_salida: &str,
// // ) -> opencv::Result<()> {
// //     if !std::path::Path::new(carpeta_salida).exists() {
// //         fs::create_dir_all(carpeta_salida).expect("no se pudo crear la carpeta");
// //         println!("Carpeta '{}' creada.", carpeta_salida);
// //     }
// //
// //     let nombre_txt = format!("{}/registro_recortes.txt", carpeta_salida);
// //     let mut archivo = fs::File::create(&nombre_txt).expect("no se pudo crear el archivo txt");
// //
// //     writeln!(
// //         archivo,
// //         "=== REGISTRO DE RECORTES GENERADOS PARA EL OCR ===\n"
// //     )
// //     .unwrap();
// //
// //     for (columna, lista_imagenes) in &recortes_por_columna {
// //         writeln!(archivo, "Columna: {}", columna).unwrap();
// //         writeln!(archivo, "{}", "-".repeat(40)).unwrap();
// //
// //         for (fila_idx, img_recortada) in lista_imagenes.iter().enumerate() {
// //             let nombre_imagen = format!("{}/{}_fila_{}.png", carpeta_salida, columna, fila_idx + 1);
// //
// //             imgcodecs::imwrite(&nombre_imagen, img_recortada, &Vector::new())?;
// //
// //             writeln!(
// //                 archivo,
// //                 "  Fila {} -> Guardada en: {}",
// //                 fila_idx + 1,
// //                 nombre_imagen
// //             )
// //             .unwrap();
// //         }
// //
// //         writeln!(archivo).unwrap();
// //     }
// //
// //     println!(
// //         "¡Listo! Las imágenes se guardaron en '{}' y el índice en '{}'",
// //         carpeta_salida, nombre_txt
// //     );
// //
// //     Ok(())
// // }
//
// type ModeloOnnx = TypedRunnableModel<TypedModel>;
//
// fn cargar_modelo(ruta_onnx: &str) -> TractResult<ModeloOnnx> {
//     let model = tract_onnx::onnx()
//         .model_for_path(ruta_onnx)?
//         .with_input_fact(
//             0,
//             InferenceFact::dt_shape(f32::datum_type(), vec![1, 1, 64, 64]),
//         )?
//         .into_optimized()?
//         .into_runnable()?;
//
//     Ok(model)
// }
//
// fn segmentar_celda(celda: &Mat) -> opencv::Result<Vec<Mat>> {
//
//     let recote_at = 6;
//     let ancho_celda = celda.cols();
//     let alto_celda = celda.rows();
//
//     if ancho_celda <= recote_at * 2 || alto_celda <= recote_at * 2 {
//         return Ok(Vec::new());
//     }
//
//     let rect_interior = Rect::new(
//         recote_at,
//         recote_at,
//         ancho_celda - recote_at * 2,
//         alto_celda - recote_at * 2,
//     );
//     let vista_interior = Mat::roi(celda, rect_interior)?;
//     let interior: Mat = vista_interior.clone_pointee();
//
//     let mut gris = Mat::default();
//     imgproc::cvt_color(&interior, &mut gris, imgproc::COLOR_BGR2GRAY, 0)?;
//
//     let mut mascara = Mat::default();
//     imgproc::threshold(
//         &gris,
//         &mut mascara,
//         127.0,
//         255.0,
//         imgproc::THRESH_BINARY_INV,
//     )?;
//
//     let mut contornos: Vector<Vector<Point>> = Vector::new();
//     imgproc::find_contours(
//         &mascara,
//         &mut contornos,
//         imgproc::RETR_EXTERNAL,
//         CHAIN_APPROX_SIMPLE,
//         Point::new(0, 0),
//     )?;
//
//     let mut cajas: Vec<Rect> = Vec::new();
//     for contorno in &contornos {
//         let rect = imgproc::bounding_rect(&contorno)?;
//
//         let area_caja = (rect.width * rect.height) as f64;
//         let area_interior = (interior.cols() * interior.rows()) as f64;
//
//         if rect.width > 3 && rect.height > 8 && area_caja < area_interior * 0.8 {
//             cajas.push(rect);
//         }
//     }
//
//     cajas.sort_by_key(|r| r.x);
//
//     let margen = 3;
//     let (ancho, alto) = (celda.cols(), celda.rows());
//
//     let mut caracteres = Vec::new();
//     for caja in &cajas {
//         let x = (caja.x - margen).max(0);
//         let y = (caja.y - margen).max(0);
//         let w = (caja.width + margen * 2).min(ancho - x);
//         let h = (caja.height + margen * 2).min(alto - y);
//
//         let rect_mar = Rect::new(x, y, w, h);
//         let vista = Mat::roi(celda, rect_mar)?;
//         caracteres.push(vista.clone_pointee());
//     }
//
//     Ok(caracteres)
// }
//
// fn le_celda(modelo: &ModeloOnnx, celda: &Mat, tipo: &str) -> opencv::Result<String> {
//     let caracteres = segmentar_celda(celda)?;
//
//     let mut resultado = String::new();
//     for carac_img in &caracteres {
//         let letra = clasificar_recorte(modelo, carac_img, tipo)?;
//         resultado.push_str(&letra);
//     }
//
//     // for (i, carac) in caracteres.iter().enumerate() {
//     //     let nombre = format!("debug_caracter{}.png", i);
//     //     imgcodecs::imwrite(&nombre, carac, &opencv::core::Vector::new())?;
//     // }
//
//     Ok(resultado)
// }
//
// fn todas_celdas(
//     modelo: &ModeloOnnx,
//     recortes: &HashMap<String, Vec<Mat>>,
//     tipos: &HashMap<String, String>,
// ) -> opencv::Result<HashMap<String, Vec<String>>> {
//     let mut resultado: HashMap<String, Vec<String>> = HashMap::new();
//
//     for (columna, celda) in recortes {
//         let tipo = tipos.get(columna).map(|s| s.as_str()).unwrap_or("STR");
//
//         let mut textos = Vec::new();
//         for celda in celda {
//             let texto = le_celda(modelo, celda, tipo)?;
//             textos.push(texto);
//         }
//
//         resultado.insert(columna.clone(), textos);
//     }
//
//     Ok(resultado)
// }
//
// fn foto_model(recorte: &Mat) -> opencv::Result<Array4<f32>> {
//     let mut gris = Mat::default();
//     imgproc::cvt_color(recorte, &mut gris, imgproc::COLOR_BGR2GRAY, 0)?;
//
//     let mut redimencionada = Mat::default();
//     imgproc::resize(
//         &gris,
//         &mut redimencionada,
//         Size::new(64, 64),
//         0.0,
//         0.0,
//         imgproc::INTER_LINEAR,
//     )?;
//
//     let mut entrada = Array4::<f32>::zeros((1, 1, 64, 64));
//     for y in 0..64 {
//         for x in 0..64 {
//             let pixel: u8 = *redimencionada.at_2d::<u8>(y, x)?;
//             entrada[[0, 0, y as usize, x as usize]] = pixel as f32 / 255.0;
//         }
//     }
//
//     Ok(entrada)
// }
//
// fn predecir_caracter(model: &ModeloOnnx, entrada: Array4<f32>) -> TractResult<Vec<f32>> {
//     let tenson_entrada: Tensor = entrada.into_tensor();
//
//     let resultado = model.run(tvec!(tenson_entrada.into()))?;
//
//     let salida = resultado[0].to_array_view::<f32>()?;
//
//     Ok(salida.iter().copied().collect())
// }
//
// fn inter_predic(provavilidades: &[f32], tipo: &str) -> String {
//     let (inicio, fin): (usize, usize) = if tipo == "NUM" { (0, 10) } else { (10, 37) };
//
//     let mut mejor_indice = inicio;
//     let mut mejor_valor = provavilidades[inicio];
//
//     for i in inicio..fin {
//         if provavilidades[i] > mejor_valor {
//             mejor_valor = provavilidades[i];
//             mejor_indice = i;
//         }
//     }
//
//     CLASES[mejor_indice].to_string()
// }
//
// fn clasificar_recorte(model: &ModeloOnnx, recorte: &Mat, tipo: &str) -> opencv::Result<String> {
//     let entrada = foto_model(recorte)?;
//
//     let probabilidades =
//         predecir_caracter(model, entrada).expect("fallo en la interferencia del modelo");
//
//     Ok(inter_predic(&probabilidades, tipo))
// }
//
// fn main() -> opencv::Result<()> {
//     // guardar_json_usuario(
//     //     "zaeth",
//     //     "granja1",
//     //     "Code_Generated_Image.png",
//     //     &["Id", "name", "Hora"],
//     //     &["NUM", "STR", "NUM"],
//     //     3,
//     // )?;
//
//     let cosa: Vec<u8> = Vec::new();
//
//     let (recortes, tipos) = recortes(&cosa, "zaeth.json")?;
//
//     let modelo = cargar_modelo("modelo_caracteres.onnx").expect("no se pudo cargar el modelo ONNX");
//
//     let resultados = todas_celdas(&modelo, &recortes, &tipos)?;
//     println!("{:#?}", resultados);
//
//     Ok(())
// }
fn main() {

}
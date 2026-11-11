use std::sync::Arc;
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_rustls::TlsAcceptor;
use tokio_rustls::rustls::ServerConfig;
use std::io::BufReader;
use std::fs::File;
use std::net::SocketAddr;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use qlite::*;

pub mod ocr;
pub mod qlite;

use ocr::*;

#[derive(Serialize, Deserialize, Debug)]
enum Color {
    Black,
    White,
    Blue,
    Green,
}

#[derive(PartialEq, Copy, Clone, Serialize, Deserialize, Debug)]
pub enum Tipe {
    #[serde(rename = "NUM")]
    Num,
    #[serde(rename = "STR")]
    Str,
}

#[derive(Serialize, Deserialize, Debug)]
struct Cor {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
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

fn cargar_acceptor() -> TlsAcceptor {
    let certs = rustls_pemfile::certs(&mut BufReader::new(File::open("cert.pem").unwrap()))
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let llave = rustls_pemfile::private_key(&mut BufReader::new(File::open("key.pem").unwrap()))
        .unwrap()
        .unwrap();

    let config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, llave)
        .unwrap();

    TlsAcceptor::from(Arc::new(config))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {

    let listener = TcpListener::bind("127.0.0.1:12345").await?;
    let aceptor = cargar_acceptor();

    let conexion = crear_conect().await
        .expect("Error al abrir DB users");

    let conexion_for = create_conect_for().await
        .expect("Error al abrir DB formats");

    loop {
        let (socket, addr): (TcpStream, SocketAddr) = listener.accept().await?;
        let aceceptor = aceptor.clone();
        let conexion = conexion.clone();
        let conexion_for = conexion_for.clone();

        println!("Nuevo cliente: {}", addr);

        tokio::spawn(async move {
            match aceceptor.accept(socket).await {
                Ok(socket_tls) => {
                    if let Err(e) = client(socket_tls, conexion, conexion_for).await {
                        eprintln!("Error con {}: {}", addr, e);
                    }
                }
                Err(e) => eprintln!("Fallo TLS con {}: {}", addr, e),
            }
        });
    }
}

// enum TipoMensanje {
//     SubirArchivo,
//     Correccion,
// }

async fn client(
    mut socket: tokio_rustls::server::TlsStream<TcpStream>,
    conexion: tokio_rusqlite::Connection,
    conexion_for: tokio_rusqlite::Connection,
) -> std::io::Result<()> {
    let mut user: String = String::new();
    loop {

        let mut tipe_buf = [0u8; 1];
        match socket.read_exact(&mut tipe_buf).await {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                println!("Cliente se desconecto");
                break;
            }
            Err(e) => { return Err(e) }
        }

        let tipo = tipe_buf[0];

        if tipo == 0 {
            eprintln!("No se que paso!");
        }

        else if tipo == 1 {
            let mut len_buf = [0u8; 1];
            socket.read_exact(&mut len_buf).await?;
            let len_user = len_buf[0] as usize;

            let mut user_buf = vec![0u8; len_user];
            socket.read_exact(&mut user_buf).await?;

            socket.read_exact(&mut len_buf).await?;
            let len_pass = len_buf[0] as usize;

            let mut pass_buf = vec![0u8; len_pass];
            socket.read_exact(&mut pass_buf).await?;

            let user1 = &String::from_utf8_lossy(&user_buf);
            user = user1.to_string();

            let pass = &String::from_utf8_lossy(&pass_buf);

            let resultado = user_ver_con(
                &conexion,
                user1.to_string(),
                pass.to_string(),
                1,
            ).await;

            let mut valor: bool = false;

            match resultado {
                Ok(UserRe::Valido(true)) => {
                    valor = true;
                    // aquí luego mandas algo de vuelta al cliente confirmando el login
                }
                Ok(UserRe::Valido(false)) => {
                    valor = false;
                }
                Ok(UserRe::Usuari(_)) => {
                    // no debería pasar con tipe=1, pero el match debe cubrir todas las variantes
                }
                Err(e) => {
                    eprintln!("Error consultando usuario: {}", e);
                }
            }

            let byte = if valor { 1u8 } else { 0u8 };

            socket.write_all(&[byte]).await?;

            let nombres = list_formats(&conexion_for, user.clone()).await.unwrap_or_default();

            let datos = bincode::serde::encode_to_vec(
                nombres,
                bincode::config::standard()
            ).unwrap();

            let len = (datos.len() as u32).to_be_bytes();

            socket.write_all(&len).await?;
            socket.write_all(&datos).await?;

            continue
        }

        else if tipo == 2 {
            let mut log_bytes = [0u8; 4];
            socket.read_exact(&mut log_bytes).await?;

            let longitud = u32::from_be_bytes(log_bytes) as usize;

            let mut img = vec![0u8; longitud];
            socket.read_exact(&mut img).await?;

            socket.read_exact(&mut log_bytes).await?;
            let log_datos = u32::from_be_bytes(log_bytes) as usize;

            let mut datos_buf = vec![0u8; log_datos];
            socket.read_exact(&mut datos_buf).await?;

            let (datos_list, _): (Vec<Datos>, usize) = bincode::serde::decode_from_slice(
                &datos_buf,
                bincode::config::standard(),
            ).unwrap();

            let mut format_map = IndexMap::new();

            for datos in &datos_list {
                let (name_co, tipes): (Vec<String>, Vec<Tipe>) = datos.colum
                    .iter()
                    .map(|(name, tipo)| (name.clone(), *tipo))
                    .unzip();
                let names: Vec<&str> = name_co.iter().map(|s| s.as_str()).collect();

                match detectar(&img, datos.colums, datos, &names, &tipes) {
                    Ok(json_u) => match serde_json::from_str::<JsonFinal>(&json_u) {
                        Ok(formato_parcial) => {
                            for (_, formato) in formato_parcial.formatos {
                                format_map.insert(datos.name.clone(), formato);
                            }
                        }
                        Err(e) => eprintln!("No se pudo parsear la respuesta de '{}': {} -> {:?}", datos.name, e, json_u),
                    },
                    Err(e) => eprintln!("detectar() falló para '{}': {}", datos.name, e),
                }
            }

            let json_fin = JsonFinal { formatos: format_map};
            let text = serde_json::to_string_pretty(&json_fin)?.into_bytes();

            let lene = (text.len() as u32).to_be_bytes();

            socket.write_all(&lene).await?;
            socket.write_all(&text).await?;

            continue
        }

        else if tipo == 3 {
            let mut len_buf = [0u8; 1];
            socket.read_exact(&mut len_buf).await?;
            let len_user = len_buf[0] as usize;

            let mut user_buf = vec![0u8; len_user];
            socket.read_exact(&mut user_buf).await?;

            socket.read_exact(&mut len_buf).await?;
            let len_pass = len_buf[0] as usize;

            let mut pass_buf = vec![0u8; len_pass];
            socket.read_exact(&mut pass_buf).await?;

            let user1 = String::from_utf8_lossy(&user_buf).to_string();
            let pass = String::from_utf8_lossy(&pass_buf).to_string();

            meter_user( User {
                id: 0,
                name: user1,
                password: pass,
            }, &conexion
            ).await.unwrap();

            let byte = 1u8;

            socket.write_all(&[byte]).await?;

            continue
        }

        else if tipo == 4 {

            let mut log_bytes = [0u8; 4];

            socket.read_exact(&mut log_bytes).await?;
            let log_datos = u32::from_be_bytes(log_bytes) as usize;

            let mut datos_buf = vec![0u8; log_datos];
            socket.read_exact(&mut datos_buf).await?;

            let (contenido, _): (JsonFinal, usize) = bincode::serde::decode_from_slice(
                &datos_buf,
                bincode::config::standard(),
            ).unwrap();

            for (name, _formato) in &contenido.formatos {
                meter_format(user.clone(), name.clone(), &conexion_for).await.unwrap();
            }

            guardar_json_usuario(&user, contenido).unwrap();

            let nombres = list_formats(&conexion_for, user.clone()).await.unwrap_or_default();

            let datos = bincode::serde::encode_to_vec(
                nombres,
                bincode::config::standard()
            ).unwrap();

            let len = (datos.len() as u32).to_be_bytes();

            socket.write_all(&len).await?;
            socket.write_all(&datos).await?;

            continue
        }

        else if tipo == 5 {

            let mut len_buf = [0u8; 2];
            socket.read_exact(&mut len_buf).await?;
            let len_name = u16::from_be_bytes(len_buf) as usize;

            let mut name_buf = vec![0u8; len_name];
            socket.read_exact(&mut name_buf).await?;

            let name = String::from_utf8_lossy(&name_buf).to_string();

            let path = format!("{}.json", user.clone());

            let arch = std::fs::read_to_string(&path)?;
            let datos: JsonFinal = serde_json::from_str(&arch)?;

            if let Some(_) = datos.formatos.get(&name) {
                eprintln!("Encontrado el formato: {}", name);
            } else {
                eprintln!("No se encontró el formato: {}", name);
            }
        }

        else if tipo == 6 {

        }

        else { println!("No se que es esto: {}", tipo) }
    }

    Ok(())
}

// #[tokio::main]
// async fn main() -> Result<(), Box<dyn std::error::Error>> {
//     let client = reqwest::Client::new();
//
//     let respuesta = client
//         .get("https://httpbin.org/get")
//         .send()
//         .await?;
//
//     let texto = respuesta.text().await?;
//     println!("'{}'", texto);
//
//     Ok(())
// }
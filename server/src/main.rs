use std::sync::Arc;
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_rustls::TlsAcceptor;
use tokio_rustls::rustls::ServerConfig;
use std::io::BufReader;
use std::fs::File;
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
enum Tipe {
    Num,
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
    colums: usize,
    colum: Vec<(String, Tipe)>,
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

    let conexion = crear_conect().await.expect("Error al abrir DB");

    loop {
        let (socket, addr) = listener.accept().await?;
        let aceceptor = aceptor.clone();
        let conexion = conexion.clone();

        println!("Nuevo cliente: {}", addr);

        tokio::spawn(async move {
            match aceceptor.accept(socket).await {
                Ok(socket_tls) => {
                    if let Err(e) = client(socket_tls, conexion).await {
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
) -> std::io::Result<()> {
    loop {
        let mut user: &str = "";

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

        if tipo == 1 {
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
            user = &user1;
            let pass = &String::from_utf8_lossy(&pass_buf);

            let resultado = user_ver_con(
                &conexion,
                user.to_string(),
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

            continue;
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

            let (datos, _): (Datos, usize) = bincode::serde::decode_from_slice(
                &datos_buf,
                bincode::config::standard(),
            ).unwrap();

            let (name_co, tipe_co): (Vec<String>, Vec<String>) = datos.colum
                .iter()
                .map(|(name, tipo)| {
                    let tipo_str = match tipo {
                        Tipe::Num => "NUM".to_string(),
                        Tipe::Str => "STR".to_string(),
                    };
                    (name.clone(), tipo_str)
                }).unzip();
            let names: Vec<&str> = name_co.iter().map(|s| s.as_str()).collect();
            let tipos_str: Vec<&str> = tipe_co.iter().map(|s| s.as_str()).collect();

            let text = match detectar(&img, datos.colums, &datos, &names, &tipos_str) {
                Ok(res) => res.into_bytes(),
                Err(e) => {
                    eprintln!("Error en OCR: {}", e);
                    format!("{{\"error\": \"{}\"}}", e).into_bytes()
                }
            };
            let lene = (text.len() as u32).to_be_bytes();

            socket.write_all(&lene).await?;
            socket.write_all(&text).await?;

            println!("Has iniciado correctamente sesion: {}", user);

            continue;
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

            guardar_json_usuario(user, contenido).unwrap();
        }

        else if tipo == 5 { println!("Es un archivo") }
        else if tipo == 6 { println!("Es una correccion") }
        else { println!("No se que es esto: {}", tipo) }

        let mut log_bytes = [0u8; 4];
        socket.read_exact(&mut log_bytes).await?;

        let longitud = u32::from_be_bytes(log_bytes) as usize;
        println!("Esperando {} bytes", longitud);

        let mut msj_buf = vec![0u8; longitud];
        socket.read_exact(&mut msj_buf).await?;

        println!("ya llego el mensaje");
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
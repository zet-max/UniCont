use std::fs::File;
use std::io::BufReader;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;
use tokio_rustls::rustls::{ClientConfig, RootCertStore};

pub struct ClienteTcp {
    stream: TlsStream<TcpStream>,
}

impl ClienteTcp {
    pub async fn conectar(direccion: &str) -> std::io::Result<Self> {
        let mut raiz = RootCertStore::empty();
        let cets = rustls_pemfile::certs(&mut BufReader::new(File::open("cert.pem")?))
            .collect::<Result<Vec<_>, _>>()?;
        for c in cets {
            raiz.add(c).unwrap();
        }

        let config = ClientConfig::builder()
            .with_root_certificates(raiz)
            .with_no_client_auth();

        let conector = TlsConnector::from(Arc::new(config));
        let tcp = TcpStream::connect(direccion).await?;
        let nombre = "localhost".try_into().unwrap();

        let stream = conector.connect(nombre, tcp).await?;
        Ok(Self { stream })
    }

    pub async fn user(
        &mut self,
        user: &[u8],
        password: &[u8],
        tipo: u8
    ) -> std::io::Result<(bool, Vec<String>)> {

        let len1 = user.len() as u8;
        let len2 = password.len() as u8;

        self.stream.write_all(&[tipo]).await?;
        self.stream.write_all(&[len1]).await?;
        self.stream.write_all(&user).await?;
        self.stream.write_all(&[len2]).await?;
        self.stream.write_all(&password).await?;

        let mut buf_bool = [0u8; 1];

        self.stream.read_exact(&mut buf_bool).await?;

        let mut len_buf = [0u8; 4];
        self.stream.read_exact(&mut len_buf).await?;
        let len = u32::from_be_bytes(len_buf) as usize;

        let mut datos_buf  = vec![0u8; len];
        self.stream.read_exact(&mut datos_buf).await?;

        let (nombre, _): (Vec<String>, usize) = bincode::serde::decode_from_slice(
            &datos_buf,
            bincode::config::standard(),
        ).unwrap();

        let mi_bool: bool = buf_bool[0] != 0;
        Ok((mi_bool, nombre))
    }

    pub async fn plan_multi(
        &mut self,
        img: &[u8],
        datos: &Vec<crate::template::Datos>,
        tipo: u8,
    ) -> std::io::Result<String> {
        let bytes = bincode::serde::encode_to_vec(datos, bincode::config::standard()).unwrap();

        let len = (img.len() as u32).to_be_bytes();
        let len1 = (bytes.len() as u32).to_be_bytes();

        self.stream.write_all(&[tipo]).await?;
        self.stream.write_all(&len).await?;
        self.stream.write_all(img).await?;
        self.stream.write_all(&len1).await?;
        self.stream.write_all(&bytes).await?;

        let mut bytes = [0u8; 4];
        self.stream.read_exact(&mut bytes).await?;
        let len_datos = u32::from_be_bytes(bytes) as usize;

        let mut datos_buf = vec![0u8; len_datos];
        self.stream.read_exact(&mut datos_buf).await?;

        let datos_enviar = String::from_utf8(datos_buf).unwrap();

        Ok(datos_enviar)
    }

    pub async fn plan_final(
        &mut self,
        datos_fin: &crate::template::Plantillas,
        tipo: u8,
    ) -> std::io::Result<Vec<String>> {
        let bytes = bincode::serde::encode_to_vec(datos_fin, bincode::config::standard()).unwrap();

        let len1 = (bytes.len() as u32).to_be_bytes();

        self.stream.write_all(&[tipo]).await?;
        self.stream.write_all(&len1).await?;
        self.stream.write_all(&bytes).await?;

        let mut len_buf = [0u8; 4];
        self.stream.read_exact(&mut len_buf).await?;
        let len = u32::from_be_bytes(len_buf) as usize;

        let mut datos_buf  = vec![0u8; len];
        self.stream.read_exact(&mut datos_buf).await?;

        let (nombre, _): (Vec<String>, usize) = bincode::serde::decode_from_slice(
            &datos_buf,
            bincode::config::standard(),
        ).unwrap();

        Ok(nombre)
    }

    pub async fn enviar(&mut self, mensaje: &[u8], tipo: u8) -> std::io::Result<()> {
        let len1 = (mensaje.len() as u16).to_be_bytes();

        self.stream.write_all(&[tipo]).await?;
        self.stream.write_all(&len1).await?;
        self.stream.write_all(&mensaje).await?;
        self.stream.flush().await?;

        Ok(())
    }
    
    pub async fn foto_mo(&mut self, foto: &[u8], tipo: u8) -> std::io::Result<()> {
        let len1 = (foto.len() as u32).to_be_bytes();

        self.stream.write_all(&[tipo]).await?;
        self.stream.write_all(&len1).await?;
        self.stream.write_all(&foto).await?;
        self.stream.flush().await?;

        Ok(())
    }

    pub async fn etc(&mut self, uno: &[u8], dos: &[u8], tipo: u8) -> std::io::Result<bool> {
        let len1 = uno.len() as u8;
        let len2 = dos.len() as u8;

        self.stream.write_all(&[tipo]).await?;
        self.stream.write_all(&[len1]).await?;
        self.stream.write_all(&uno).await?;
        self.stream.write_all(&[len2]).await?;
        self.stream.write_all(&dos).await?;

        let mut buf_bool = [0u8; 1];

        self.stream.read_exact(&mut buf_bool).await?;

        let mi_bool: bool = buf_bool[0] != 0;
        Ok(mi_bool)
    }
}

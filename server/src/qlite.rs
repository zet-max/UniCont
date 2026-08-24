use tokio_rusqlite::{Connection, Result};

pub struct User {
    pub id: i32,
    pub name: String,
    pub password: String,
}

pub enum UserRe {
    Valido(bool),
    Usuari(User),
}

// 1. Crear la conexión asíncrona
pub async fn crear_conect() -> Result<Connection> {
    let conexion = Connection::open("users.db").await?;

    conexion.call(|conn| {
        conn.execute(
            "CREATE TABLE IF NOT EXISTS users (
                id INTEGER PRIMARY KEY,
                user TEXT NOT NULL,
                password TEXT NOT NULL
            )",
            (),
        )?;
        Ok(())
    }).await?;

    Ok(conexion)
}

// 2. Insertar usuario asíncronamente
pub async fn meter_user(user: User, connection: &Connection) -> Result<()> {
    connection.call(move |conn| {
        conn.execute(
            "INSERT INTO users (user, password) VALUES (?1, ?2)",
            (&user.name, &user.password),
        )?;
        Ok(())
    }).await
}

// 3. Verificar / obtener usuario
pub async fn user_ver_con(connection: &Connection, name: String, pass: String, tipe: u8) -> Result<UserRe> {
    connection.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT id, user, password FROM users WHERE user = ?1"
        )?;

        let result = stmt.query_row([&name], |fila| {
            Ok(User {
                id: fila.get(0)?,
                name: fila.get(1)?,
                password: fila.get(2)?,
            })
        });

        if tipe == 1 {
            match result {
                Ok(user) => Ok(UserRe::Valido(user.password == pass)),
                Err(rusqlite::Error::QueryReturnedNoRows) => Ok(UserRe::Valido(false)),
                Err(e) => Err(e),
            }
        } else {
            match result {
                Ok(user) => Ok(UserRe::Usuari(user)),
                Err(e) => Err(e),
            }
        }
    }).await
}
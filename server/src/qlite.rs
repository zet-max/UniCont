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

pub async fn create_conect_for() -> Result<Connection> {
    let conexion = Connection::open("formats.db").await?;

    conexion.call(|conn| {
        conn.execute(
            "CREATE TABLE IF NOT EXISTS formats (
                owner TEXT NOT NULL,
                name TEXT NOT NULL
            )",
            (),
        )?;
        Ok(())
    }).await?;

    Ok(conexion)
}

pub async fn meter_user(user: User, connection: &Connection) -> Result<()> {
    connection.call(move |conn| {
        conn.execute(
            "INSERT INTO users (user, password) VALUES (?1, ?2)",
            (&user.name, &user.password),
        )?;
        Ok(())
    }).await
}

pub async fn meter_format(user: String, name: String, inde: u8, connection: &Connection) -> Result<()> {
    connection.call(move |conn| {
        conn.execute(
            "INSERT INTO formats (owner, name, inde) VALUES (?1, ?2, ?3)",
            (&user ,&name, &inde),
        )?;
        Ok(())
    }).await
}

pub async fn list_formats(connection: &Connection, user: String) -> Result<Vec<String>> {
    connection.call(move |conn| {
        let mut stmt = conn.prepare("SELECT name FROM formats WHERE owner = ?1")?;
        let nombres = stmt.query_map([&user], |fila| fila.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<String>>>()?;
        Ok(nombres)
    }).await
}

pub async fn elim_format(connection: &Connection, name: String, user: String) -> Result<()> {
    let user = user.to_string();
    let name = name.to_string();

    connection.call(move |conn| {
        conn.execute(
            "DELETE FROM formats WHERE user = ?1 AND name = ?2",
            (&user, &name),
        )?;
        Ok(())
    }).await
}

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
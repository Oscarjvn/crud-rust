// mi_crud_rust/src/database/mod.rs

use mysql::*;
use mysql::prelude::*;

#[derive(Debug, PartialEq, Eq)]
pub struct Tarea {
    pub id: i32,
    pub descripcion: String,
    pub completada: bool,
}


pub fn get_pool() -> Result<Pool> {
    // **IMPORTANTE:** Reemplaza con tus credenciales reales.
    let url = "mysql://user:password@localhost:3306/crud_rust";
    let pool = Pool::new(url)?;
    
    // Opcional: Ejecutar la creación de la tabla si no existe
    let mut conn = pool.get_conn()?;
    conn.query_drop(
        r"CREATE TABLE IF NOT EXISTS tareas (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            descripcion TEXT NOT NULL,
            completada BOOLEAN NOT NULL DEFAULT FALSE
        )",
    )?;
    
    Ok(pool)
}
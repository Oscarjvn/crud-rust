// rust/src/service/mod.rs

use mysql::{prelude::*, params, Conn, PooledConn, Result};

use crate::database::Tarea; // Importamos la struct Tarea definida en database

// --- C: CREATE ---
pub fn crear_tarea(conn: &mut PooledConn, descripcion: &str) -> Result<i32> {
    conn.exec_drop(
        "INSERT INTO tareas (descripcion, completada) VALUES (:descripcion, :completada)",
        params! { "descripcion" => descripcion, "completada" => false, },
    )?;
    Ok(conn.last_insert_id() as i32)
}

// --- R: READ ---
pub fn leer_tareas(conn: &mut PooledConn) -> Result<Vec<Tarea>> {
    conn.query_map(
        "SELECT id, descripcion, completada FROM tareas",
        |(id, descripcion, completada)| Tarea { id, descripcion, completada },
    )
}

// --- U: UPDATE ---
pub fn actualizar_tarea(conn: &mut PooledConn, id: i32, completada: bool) -> Result<()> {
    conn.exec_drop(
        "UPDATE tareas SET completada = :completada WHERE id = :id",
        params! { "completada" => completada, "id" => id, },
    )?;
    Ok(())
}

// --- D: DELETE ---
pub fn eliminar_tarea(conn: &mut PooledConn, id: i32) -> Result<()> {
    conn.exec_drop(
        "DELETE FROM tareas WHERE id = :id",
        params! { "id" => id, },
    )?;
    Ok(())
}
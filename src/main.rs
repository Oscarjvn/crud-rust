// crud/src/main.rs

// 1. Declaración de Módulos (necesario para usar las carpetas como módulos)
mod database;
mod service;

use database::get_pool; // Importa la función de conexión
use service::{crear_tarea, leer_tareas, actualizar_tarea, eliminar_tarea}; // Importa las funciones CRUD
use mysql::prelude::*; // Necesario para Conn y Result

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    // 2. Inicializar Pool y obtener Conexión
    println!("🔌 Intentando conectar a la base de datos...");
    let pool = get_pool()?;
    let mut conn = pool.get_conn()?;
    println!("✅ Conexión establecida exitosamente.");

    // --- Demostración del CRUD ---

    // C: CREATE
    let nueva_id = crear_tarea(&mut conn, "Organizar código Rust por módulos")?;
    println!("\n🟢 Tarea creada con ID: {}", nueva_id);

    // R: READ (1)
    println!("\n🔵 Tareas después de la creación:");
    for t in leer_tareas(&mut conn)? {
        println!("  [ID: {}] - {}", t.id, t.descripcion);
    }

    // U: UPDATE
    actualizar_tarea(&mut conn, nueva_id, true)?;
    println!("\n🟡 Tarea con ID {} marcada como COMPLETADA.", nueva_id);

    // R: READ (2)
    println!("\n🔵 Tareas después de la actualización:");
    for t in leer_tareas(&mut conn)? {
        println!("  [ID: {}] - {} (Completada: {})", t.id, t.descripcion, t.completada);
    }
    
    // D: DELETE
    eliminar_tarea(&mut conn, nueva_id)?;
    println!("\n🔴 Tarea con ID {} eliminada.", nueva_id);

    // R: READ (3)
    println!("\n🔵 Tareas restantes:");
    let restantes = leer_tareas(&mut conn)?;
    if restantes.is_empty() {
        println!("  (No quedan tareas.)");
    }

    Ok(())
}
//! Spanish panel labels and messages. Device names, keys and units are unchanged.
pub fn ui(en: &str) -> Option<&'static str> {
    Some(match en {
        "Graphics" => "Gráficos",
        "Display" => "Pantalla",
        "Controls" => "Controles",
        "Key bindings" => "Teclas",
        "Advanced" => "Avanzado",
        "Image quality" => "Calidad de imagen",
        "Smoothness and response" => "Fluidez y respuesta",
        "Detail" => "Detalle",
        "Effects" => "Efectos",
        "Experimental" => "Experimental",
        "More" => "Más opciones",
        "Screen" => "Pantalla",
        "Brightness and HDR" => "Brillo y HDR",
        "Camera" => "Cámara",
        "Overlays" => "Paneles",
        "Controller" => "Mando",
        "Mouse" => "Ratón",
        "Keyboard" => "Teclado",
        "Driving" => "Conducción",
        "On foot" => "A pie",
        "Combat" => "Combate",
        "Vehicles" => "Vehículos",
        "Aircraft" => "Aeronaves",
        "Phone and menus" => "Teléfono y menús",
        "Minigames" => "Minijuegos",
        "Layouts and defaults" => "Perfiles y valores iniciales",
        "Rendering" => "Renderizado",
        "Engine overrides" => "Ajustes del motor",
        "Console settings that were never tested on PC. Some do nothing, and some can break the picture." => {
            "Estas opciones de consola no se han probado en PC. Algunas no tienen efecto y otras pueden causar errores de imagen."
        }
        "Shadows and ray tracing" => "Sombras y trazado de rayos",
        "Lighting and fog" => "Iluminación y niebla",
        "Water and reflections" => "Agua y reflejos",
        "Textures and distance" => "Texturas y distancia",
        "World, vehicles and people" => "Mundo, vehículos y personajes",
        "Cancel" => "Cancelar",
        "Clear" => "Borrar",
        "Hide" => "Ocultar",
        "Move" => "Mover",
        "Change" => "Cambiar",
        "Tabs" => "Pestañas",
        "Next group" => "Sig. grupo",
        "Next tab" => "Sig. pestaña",
        "Game" => "Juego",
        "Environment" => "Entorno",
        "Next start" => "Al reiniciar",
        "Now" => "Ahora",
        "Now, the picture resets once" => "Ahora, con un reinicio de imagen",
        "Now, saved to bindings.ini" => "Ahora, se guarda en bindings.ini",
        "Applies" => "Se aplica",
        "Default" => "Por defecto",
        "Press again to reset" => "Pulsa de nuevo para restablecer",
        "Press a key" => "Pulsa una tecla",
        "Apply" => "Aplicar",
        "Reset" => "Restablecer",
        "File:" => "Archivo",
        "This run:" => "En uso",
        "No hooks for this build: the title's settings are not changed." => {
            "Esta versión no admite cambios en los ajustes del juego."
        }
        "Press any keyboard key or Mouse1..Mouse5 to bind. Esc cancels; Delete clears." => {
            "Pulsa una tecla o un botón del ratón del 1 al 5. Esc cancela y Supr borra la asignación."
        }
        "Rebind cancelled." => "Asignación cancelada.",
        "Bound to" => "Asignado a",
        "Binding cleared." => "Asignación borrada.",
        "Reset all controls to defaults." => "Se restablecieron todos los controles.",
        "Layout preset applied." => "Perfil de controles aplicado.",
        "Mouse & Keyboard inactive (check Enabled=1 or bindings.ini syntax)." => {
            "El teclado y el ratón están desactivados. Comprueba Enabled=1 y el formato de bindings.ini."
        }
        "Could not save bindings.ini." => "No se pudo guardar bindings.ini.",
        "Could not save settings.ini. Check file access and try again." => {
            "No se pudo guardar settings.ini. Comprueba los permisos del archivo e inténtalo de nuevo."
        }
        ", from the next start" => ", al reiniciar",
        "Close" => "Cerrar",
        "VRAM in use" => "VRAM en uso",
        "Reset to default" => "Restablecer",
        "Jump to group" => "Ir al grupo",
        "real FPS" => "FPS reales",
        "Frame gen" => "Gen. de FPS",
        "1% low" => "Mín. 1 %",
        "1% low " => "Mín. 1 % ",
        "0.1% low" => "Mín. 0,1 %",
        "Longest, last minute" => "Máx. del último minuto",
        "VRAM" => "VRAM",
        "Real frame time" => "Tiempo real por fotograma",
        "Frame time" => "Tiempo por fotograma",
        "GPU" => "GPU",
        "CPU" => "CPU",
        "Whole PC" => "Equipo",
        "Busiest thread" => "Hilo más ocupado",
        "RAM" => "RAM",
        "Copied per frame" => "Copia por fotograma",
        "Windows budget" => "Límite de Windows",
        "Shared memory" => "Memoria compartida",
        "Reflex Frame Warp" => "Reflex Frame Warp",
        "Input age" => "Retraso de entrada",
        "Warp GPU time" => "Tiempo de GPU",
        "Pipelines" => "Canalizaciones",
        "In progress" => "En curso",
        "Streamed" => "Carga dinámica",
        "Textures" => "Texturas",
        "Geometry" => "Geometría",
        "Ray tracing" => "Trazado de rayos",
        "Copies" => "Copias",
        "Bindings" => "Asignaciones",
        "Frame generation" => "Generación de fotogramas",
        "Sharpening" => "Nitidez",
        "Ray Reconstruction" => "Reconstrucción de rayos",
        "Upload" => "Envío a la GPU",
        "Readback" => "Lectura",
        "Other" => "Otros",
        "Ready" => "Listo",
        "Calibrating" => "Calibrando",
        "Missing Frame Warp library" => "Falta la biblioteca de Frame Warp",
        "VRAM is full" => "VRAM llena",
        "Low Windows commit headroom" => "Poca memoria comprometible en Windows",
        "Shared GPU memory is low" => "Queda poca memoria gráfica compartida",
        "Check the Windows page file" => "Revisa el archivo de paginación de Windows",
        "Close background apps" => "Cierra aplicaciones en segundo plano",
        "Preparing shaders" => "Preparando sombreadores",
        "Stutters should ease when this finishes" => "Los tirones deberían disminuir al terminar",
        "Raise the frame rate limit in F10" => "Sube el límite de FPS en F10",
        "F10 has no higher frame rate limit" => "Ya se usa el límite máximo de F10",
        "GPU is the limit" => "La GPU limita los FPS",
        "CPU is the limit" => "La CPU limita los FPS",
        "Turn off Neural Rendering or lower the upscaling mode" => {
            "Desactiva el renderizado neuronal o reduce la escala interna"
        }
        "Turn on frame generation or lower the upscaling mode" => {
            "Activa la generación de fotogramas o reduce la escala interna"
        }
        "Turn on upscaling" => "Activa el reescalado",
        "Lower the upscaling mode" => "Reduce la resolución interna",
        "Close background apps. Lower graphics won't help" => {
            "Cierra aplicaciones en segundo plano. Bajar la calidad gráfica no ayudará"
        }
        "Turn on upscaling, then frame generation" => "Activa el reescalado y después la generación de fotogramas",
        "Turn on frame generation. Lower graphics won't help" => {
            "Activa la generación de fotogramas. Bajar la calidad gráfica no ayudará"
        }
        "Turn off Neural Rendering or lower the texture quality" => {
            "Desactiva el renderizado neuronal o baja la calidad de las texturas"
        }
        "Turn off Ray Reconstruction or lower the texture quality" => {
            "Desactiva la reconstrucción de rayos o baja la calidad de las texturas"
        }
        "Turn on upscaling or lower the texture quality" => "Activa el reescalado o baja la calidad de las texturas",
        "Lower the texture quality or upscaling mode" => "Baja la calidad de las texturas o la resolución interna",
        "VRAM nearly full" => "VRAM casi llena",
        "FPS drops, stutters and blurry textures are likely." => {
            "Puede haber tirones, caídas de FPS y texturas borrosas."
        }
        "Check Memory > Committed in Task Manager and the Windows page file." => {
            "Revisa la memoria confirmada en el Administrador de tareas y el archivo de paginación."
        }
        "The game may stutter or crash. Close background apps." => {
            "El juego puede dar tirones o cerrarse. Cierra aplicaciones en segundo plano."
        }
        "The game may stutter or show objects late until the shaders are ready." => {
            "Hasta que se preparen los sombreadores puede haber tirones u objetos que aparecen tarde."
        }
        "Settings" => "Ajustes",
        "Dismiss" => "Ocultar",
        "Performance alerts dismissed until you restart the game." => {
            "Avisos de rendimiento ocultos hasta que reinicies el juego."
        }
        "Compiling pipelines" => "Compilando canalizaciones",
        "No effect while HDR10 is inactive." => "Sin efecto mientras HDR10 esté desactivado.",
        "Rain Fix unavailable. Requires the weather hook for build 1.0.2.1." => {
            "La corrección de la lluvia necesita la función de clima de la versión 1.0.2.1."
        }
        "Stick response inactive on this build. Your choices are saved." => {
            "Esta versión no admite ajustar los sticks. Tus preferencias se han guardado."
        }
        "Crowd density hooks are unavailable for this build." => {
            "Esta versión del juego no permite cambiar la densidad de peatones."
        }
        "Traffic density hooks are unavailable for this build." => {
            "Esta versión del juego no permite cambiar la densidad de tráfico."
        }
        "AMD Radeon cards only." => "Solo disponible para AMD Radeon.",
        "Paused while XeSS frame generation uses Intel XeLL." => {
            "En pausa mientras la generación de fotogramas de XeSS usa Intel XeLL."
        }
        "Paused while frame generation runs." => "En pausa mientras se generan fotogramas.",
        "Given to the driver at the title's next frame." => {
            "El controlador recibirá el cambio en el próximo fotograma."
        }
        "The driver refused it." => "El controlador rechazó el ajuste.",
        "The driver refused the mode." => "El controlador rechazó el modo.",
        "now: borderless fullscreen" => "En uso, pantalla completa sin bordes.",
        "now: windowed" => "En uso, modo ventana.",
        "not in effect: the title's band choice is not the layer's on this build" => {
            "Sin efecto. Esta versión del juego selecciona sus propios niveles de textura."
        }
        "Requested, but Windows HDR is off on this display (running SDR)." => {
            "Se solicitó HDR, pero está desactivado en Windows para esta pantalla. Se usa SDR."
        }
        "FSR's own sharpening (RCAS)." => "Se usa el filtro de nitidez RCAS de FSR.",
        "The title's own upscaler is not sharpened." => "El reescalado del juego no aplica nitidez adicional.",
        "Unavailable (NGX SuperSamplingDenoising missing; check bin/dlss/nvngx_dlssd.dll)." => {
            "Falta NGX SuperSamplingDenoising. Comprueba bin/dlss/nvngx_dlssd.dll."
        }
        "Fell back to DLSS SR after driver refusals." => {
            "Se volvió a DLSS SR porque el controlador rechazó la petición."
        }
        "Off (DLSS Super Resolution active)." => "Desactivado. DLSS Super Resolution está activo.",
        "On (waiting for G-buffer pass)." => "Activo, esperando el pase del búfer G.",
        "Needs the layer's upscaler (DLSS or FSR) on." => "Requiere activar el reescalado con DLSS o FSR.",
        "building the network" => "Preparando la red",
        "waiting for the first frame" => "Esperando el primer fotograma",
        "loading the library" => "Cargando la biblioteca",
        "Waits for the title's frame reset." => "Pendiente del próximo reinicio de imagen.",
        "Taken at the next start." => "Se aplica al reiniciar.",
        "FSR answers." => "FSR activo.",
        "DLSS answers." => "DLSS activo.",
        "XeSS answers." => "XeSS activo.",
        "not readied" => "sin inicializar",
        "the newest" => "la más reciente",
        " (the card's default)" => " (predeterminada de la GPU)",
        "linear HDR" => "HDR lineal",
        " FSR's own RCAS sharpens instead." => " Se usa el filtro RCAS de FSR.",
        _ => return None,
    })
}

pub fn binding(key: &str) -> Option<(&'static str, &'static str)> {
    Some(match key {
        "MoveUp" => (
            "Avanzar o acelerar",
            "Mueve el personaje hacia delante. Con la conducción por teclado, acelera el vehículo.",
        ),
        "MoveDown" => (
            "Retroceder o frenar",
            "Mueve el personaje hacia atrás. Con la conducción por teclado, frena o activa la marcha atrás.",
        ),
        "MoveLeft" => ("Moverse hacia la izquierda", "Simula el movimiento del stick izquierdo hacia la izquierda."),
        "MoveRight" => ("Moverse hacia la derecha", "Simula el movimiento del stick izquierdo hacia la derecha."),
        "Sprint" => ("Esprintar", "Tecla opcional para esprintar al moverte según el modo de carrera elegido."),
        "RT" => ("Disparar (RT)", "Simula el gatillo derecho para disparar a pie o acelerar en una aeronave."),
        "LT" => ("Apuntar (LT)", "Simula el gatillo izquierdo para apuntar a pie o desacelerar en una aeronave."),
        "A" => ("Correr o aceptar (A)", "Corre con el esquema clásico y confirma las opciones de los menús."),
        "B" => ("Recargar o volver (B)", "Recarga con el esquema clásico y cancela o vuelve atrás en los menús."),
        "X" => (
            "Saltar o atacar (X)",
            "Salta, trepa o ataca cuerpo a cuerpo. En vehículos permite otras acciones, como cambiar de arma.",
        ),
        "Y" => ("Entrar o salir (Y)", "Sube al vehículo o sal de él."),
        "LB" => ("Rueda de armas (LB)", "Abre la rueda de armas o accede al equipamiento."),
        "RB" => ("Cubrirse o disparar (RB)", "Busca cobertura a pie o dispara desde un vehículo."),
        "LS" => (
            "Agacharse o tocar la bocina (LS)",
            "Pulsa el stick izquierdo para agacharte en el esquema clásico, tocar la bocina o accionar el tren de aterrizaje.",
        ),
        "RS" => ("Mirar atrás (RS)", "Simula una pulsación del stick derecho para mirar hacia atrás."),
        "Focus" => (
            "Concentración (LS + RS)",
            "Activa la habilidad especial con una sola tecla que equivale a pulsar ambos sticks.",
        ),
        "Menu" => ("Pausa (Menu)", "Abre el menú de pausa."),
        "View" => ("Cámara o mapa (View)", "Cambia la distancia de la cámara o abre el mapa."),
        "DpadUp" => ("Cruceta arriba", "Abre el teléfono del personaje."),
        "DpadDown" => ("Cruceta abajo", "Accede a la navegación rápida."),
        "DpadLeft" => ("Cruceta izquierda", "Abre el menú del vehículo."),
        "DpadRight" => ("Cruceta derecha", "Interactúa con el entorno o abre el menú del acompañante."),
        "Handbrake" => (
            "Freno de mano (A)",
            "Con la conducción por teclado, acciona el freno de mano. En barcos, la barra espaciadora conserva la función de salto.",
        ),
        "AircraftYawLeft" => (
            "Girar a la izquierda (X)",
            "Orienta la aeronave a la izquierda con la conducción por teclado. Si usas Q para girar, la barra espaciadora permite disparar.",
        ),
        "AircraftYawRight" => (
            "Girar a la derecha (B)",
            "Orienta la aeronave a la derecha con la conducción por teclado. Pulsa Supr para quitar la asignación.",
        ),
        "Headlights" => {
            ("Faros del vehículo", "Enciende o apaga los faros sin agacharte. Requiere los controles nativos de PC.")
        }
        "QuickThrow" => {
            ("Lanzar o detonar", "Lanza al apuntar o detona explosivos. Requiere los controles nativos de PC.")
        }
        "SwitchShoulder" => (
            "Cambiar de hombro",
            "Cambia de lado la cámara al apuntar a pie sin saltar. Requiere los controles nativos de PC.",
        ),
        "Dive" => ("Sumergirse", "Permite bucear al nadar. Requiere los controles nativos de PC."),
        "VehicleAim" => (
            "Apuntar desde un vehículo",
            "Apunta desde un coche o barco sin frenar ni abrir la rueda de armas. Requiere los controles nativos de PC.",
        ),
        "RightStickMouse" => (
            "Simular stick con el ratón",
            "Mantén la tecla para simular el stick derecho con el ratón en minijuegos como la pesca. Requiere apuntado nativo.",
        ),
        "LookUp" => (
            "Stick derecho arriba",
            "Simula la dirección superior del stick derecho en minijuegos. En vehículos, W y S vuelven a controlar el movimiento.",
        ),
        "LookDown" => ("Stick derecho abajo", "Simula la dirección inferior del stick derecho en minijuegos."),
        "LookLeft" => (
            "Stick derecho a la izquierda",
            "Simula un movimiento del stick derecho hacia la izquierda en minijuegos.",
        ),
        "LookRight" => {
            ("Stick derecho a la derecha", "Simula un movimiento del stick derecho hacia la derecha en minijuegos.")
        }
        _ => return None,
    })
}

/// Translate a display value without changing its settings.ini spelling.
pub fn choice<'a>(key: &str, text: &'a str) -> &'a str {
    match (key, text) {
        ("panel_position", "top-left") => "Arriba izq.",
        ("panel_position", "top-right") => "Arriba der.",
        ("panel_position", "bottom-left") => "Abajo izq.",
        ("panel_position", "bottom-right") => "Abajo der.",
        ("upscaler", "off") => "TAAU",
        ("upscaler_sharpening", "1") => "1,0",
        ("texture_detail", "1 level down") => "Mitad",
        ("texture_detail", "2 levels down") => "Un cuarto",
        ("decoration_resolution_shift" | "lens_flares_screen_res_div_exponent", shift) => match shift {
            "0" => "Completa",
            "1" => "Mitad",
            "2" => "Un cuarto",
            "3" => "1/8",
            "4" => "1/16",
            _ => shift,
        },
        (_, "dlss") => "DLSS",
        (_, "fsr") => "FSR",
        (_, "xess") => "XeSS",
        (_, "rcas") => "RCAS",
        (_, "cas") => "CAS",
        (_, "nis") => "NIS",
        (_, "default") => "Por defecto",
        (_, "Game default") => "Del juego",
        (_, "off") => "No",
        (_, "on") => "Sí",
        (_, "boost") => "Refuerzo",
        (_, "standard") => "Estándar",
        (_, "natural") => "Natural",
        (_, "cinematic") => "Cine",
        (_, "full") => "Completa",
        (_, "native") => "Nativo",
        (_, "ultra quality") => "Ultracalidad",
        (_, "quality") => "Calidad",
        (_, "balanced") => "Equilibrado",
        (_, "performance") => "Rendimiento",
        (_, "ultra performance") => "Ultrarrápido",
        (_, "borderless") => "Sin bordes",
        (_, "windowed") => "Ventana",
        (_, "linear") => "Lineal",
        (_, "quadratic") => "Cuadrática",
        (_, "auto") => "Auto",
        (_, "always") => "Siempre",
        (_, "launcher") => "Lanzador",
        (_, "low") => "Baja",
        (_, "medium") => "Media",
        (_, "high") => "Alta",
        (_, "very high") => "Muy alta",
        (_, "ultra") => "Ultra",
        (_, "keys") => "Teclas",
        (_, "xbox") => "Xbox",
        (_, "playstation") => "PlayStation",
        (_, "tap") => "Repetir A",
        (_, "holda") => "Mantener A",
        (_, "click") => "Pulsar LS",
        (_, "hold") => "Mantener LS",
        (_, "auto (1.5s)") => "Auto (1,5 s)",
        _ => text,
    }
}

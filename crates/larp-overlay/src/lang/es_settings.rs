//! Spanish names and explanations shared by the Windows launcher and F10.
//! Keys remain the ones used by settings.ini in every language.

pub fn setting(key: &str) -> Option<(&'static str, &'static str)> {
    Some(match key {
        "resolution" => (
            "Resolución",
            "El juego fija el tamaño de salida al arrancar. Para cambiarlo, elige otra resolución en el launcher antes de jugar.",
        ),
        "display_mode" => (
            "Modo de pantalla",
            "El modo sin bordes ocupa todo el monitor. Pulsa Alt+Intro para alternar entre ese modo y una ventana móvil.",
        ),
        "hdr" => {
            ("Salida HDR10", "Activa el HDR en Windows para esta pantalla. Si no está disponible, el juego usa SDR.")
        }
        "hdr_peak_brightness" => (
            "Brillo máximo en HDR",
            "Ajusta los reflejos más intensos al brillo máximo de tu pantalla en nits. El valor inicial es 1000.",
        ),
        "hdr_black_level" => (
            "Nivel de negro en HDR",
            "Un valor bajo oscurece las sombras. Súbelo si pierdes detalle en las zonas oscuras. El valor inicial es 50.",
        ),
        "hdr_brightness" => (
            "Brillo en HDR",
            "Ajusta el brillo general sin superar el máximo de la pantalla. El valor inicial es 50.",
        ),
        "hdr_paper_white" => (
            "Brillo de los menús en HDR",
            "Regula el brillo de los indicadores, los menús y los paneles F9 y F10. El valor inicial es 150 nits.",
        ),
        "frame_rate" => (
            "Límite de FPS",
            "Fija el máximo de fotogramas por segundo. Un límite que se mantiene estable puede dar mayor fluidez que uno alto con caídas frecuentes.",
        ),
        "upscaler" => (
            "Reescalado",
            "Reconstruye la imagen a la resolución de salida. Puedes usar FSR, DLSS o XeSS según tu equipo, o el TAAU del juego.",
        ),
        "upscaler_mode" => (
            "Modo de reescalado",
            "Determina la resolución interna. El modo nativo conserva todos los píxeles. Los modos de rendimiento reducen la carga de la GPU y el detalle fino.",
        ),
        "upscaler_sharpening" => (
            "Intensidad de nitidez",
            "Realza los bordes después del reescalado con FSR, DLSS o XeSS. Baja el valor si aparecen halos alrededor de los objetos.",
        ),
        "upscaler_sharpener" => (
            "Filtro de nitidez",
            "RCAS y NIS funcionan con FSR, DLSS y XeSS. Si eliges CAS con FSR, se mantiene RCAS.",
        ),
        "fsr_version" => (
            "Versión de FSR",
            "Elige FSR 4 o 3.1. Si el launcher no especifica una versión, el núcleo pide FSR 4 en las RX 9000 y 3.1 en las demás GPU.",
        ),
        "neural_rendering" => (
            "Renderizado neuronal",
            "Filtro experimental de DLSS 5 tras FSR o XeSS. Requiere una GPU y un modelo compatibles. Aumenta el uso de VRAM.",
        ),
        "neural_rendering_scale" => (
            "Resolución de la red",
            "Bajarla reduce el trabajo de la GPU y el detalle fino sin cambiar la resolución de salida.",
        ),
        "neural_reuse" => (
            "Reutilización de fotogramas",
            "Indica cuántos fotogramas reconstruir entre ejecuciones de la red. Puede aumentar los FPS a costa de memoria y de calidad en movimientos rápidos.",
        ),
        "neural_style" => (
            "Estilo de imagen",
            "Cambia al instante entre el aspecto estándar, uno más suave y otro cinematográfico.",
        ),
        "neural_intensity" => (
            "Intensidad del efecto",
            "El valor 0 elimina el efecto, 1 conserva la intensidad original de la red y 2 la duplica.",
        ),
        "neural_local_structure" => (
            "Detalle de superficies",
            "Aumenta el relieve fino que añade la red. Un valor bajo suaviza las texturas.",
        ),
        "neural_local_tone" => (
            "Contraste local",
            "Ajusta las diferencias de luz y contraste que la red añade en cada zona de la imagen.",
        ),
        "neural_auto_mask" => {
            ("Detección de piel", "Identifica la piel para ajustar por separado los detalles de las caras.")
        }
        "neural_skin_structure" => (
            "Detalle de la piel",
            "Con la detección de piel activa, −1 usa el ajuste general, 0 suaviza y 1 conserva el máximo detalle.",
        ),
        "ray_reconstruction" => (
            "Reconstrucción de rayos",
            "Usa DLSS para reducir el ruido en los reflejos y las sombras con trazado de rayos. Consume más VRAM.",
        ),
        "frame_generation" => (
            "Generación de fotogramas",
            "Inserta imágenes entre los fotogramas reales. Aumenta los FPS mostrados sin acelerar la simulación del juego. Los multiplicadores dependen de la tecnología elegida.",
        ),
        "frame_generator" => (
            "Generador de fotogramas",
            "Elige la tecnología que genera imágenes intermedias. Las opciones disponibles dependen de la GPU y de las bibliotecas instaladas.",
        ),
        "reflex" => (
            "NVIDIA Reflex",
            "Reduce la demora entre la entrada y la imagen. El modo reforzado también mantiene altas las frecuencias de la GPU.",
        ),
        "anti_lag" => (
            "AMD Anti-Lag",
            "Coordina la CPU con la GPU para reducir el retraso de los controles. Requiere una Radeon con Adrenalin 24 o posterior.",
        ),
        "frame_warp" => (
            "Reflex 2 Frame Warp",
            "Función experimental de NVIDIA que corrige la vista según el último movimiento de cámara. Requiere nvngx_latewarp.dll.",
        ),
        "frame_warp_reach" => (
            "Giro máximo de Frame Warp",
            "Limita los grados de giro por fotograma. Por encima de 1,9° pueden aparecer manchas en los bordes de la imagen.",
        ),
        "texture_detail" => (
            "Calidad de texturas",
            "Cada nivel inferior reduce a la mitad la resolución de las texturas que se cargan durante el juego. Bájalo primero si falta VRAM.",
        ),
        "depth_of_field" => (
            "Profundidad de campo",
            "Desactívala para mantener enfocados tanto los objetos cercanos como el fondo. Es un ajuste experimental.",
        ),
        "rain_fix" => (
            "Corrección de la lluvia",
            "Por defecto se usa el valor del launcher. Puedes cambiarlo al instante. Las misiones y escenas conservan su propia lluvia.",
        ),
        "swap_face_buttons" => (
            "Intercambiar botones",
            "Adapta los botones frontales del juego y del menú a las etiquetas de Nintendo. Las teclas asignadas se conservan.",
        ),
        "first_person" => {
            ("Primera persona", "Cambia a la vista del personaje a pie o en un vehículo. También puedes pulsar F7.")
        }
        "first_person_fov" => (
            "Campo de visión",
            "Ángulo horizontal de referencia en primera persona para pantallas 16:9. El zoom sigue disponible.",
        ),
        "vignette" => (
            "Viñeta",
            "Oscurece las esquinas de la imagen. Desactivarla puede aumentar ligeramente el coste del procesamiento final.",
        ),
        "aim_vignette" => (
            "Viñeta al apuntar",
            "Oscurece los bordes al apuntar o moverte deprisa. Al desactivarla también se fija la exposición. Disponible en la versión 1.0.2.1.",
        ),
        "dark_edges" => (
            "Bordes oscuros",
            "Oscurece los cuatro bordes de la pantalla. Si aparecen bloques cuadrados al quitar el efecto, vuelve a activarlo.",
        ),
        "heat_haze" => (
            "Distorsión por calor",
            "Simula la ondulación del aire caliente. Desactívala para eliminar la distorsión y conservar el cielo y la atmósfera.",
        ),
        "draw_scale" => (
            "Distancia de dibujado",
            "Determina hasta dónde conservan el detalle los objetos y la hierba. Por debajo del 100 % también se ocultan más objetos pequeños.",
        ),
        "crowd_density" => (
            "Densidad de peatones",
            "Ajusta cuántos peatones y actividades ambientales aparecen. Reducirla alivia la carga de la CPU en zonas concurridas.",
        ),
        "traffic_density" => (
            "Densidad de tráfico",
            "Ajusta la cantidad de vehículos en circulación y estacionados. Reducirla alivia la carga de la CPU en zonas con tráfico.",
        ),
        "panel_scale" => (
            "Tamaño del panel F9",
            "Cambia el tamaño del panel de rendimiento y de sus cifras. Se reduce automáticamente si no cabe en la pantalla.",
        ),
        "panel_position" => {
            ("Posición del panel F9", "Elige en qué esquina de la pantalla se muestran los datos de rendimiento.")
        }
        "menu_scale" => {
            ("Tamaño del menú F10", "Amplía o reduce el menú de ajustes y su texto. El panel permanece centrado.")
        }
        "overlay_opacity" => (
            "Opacidad de los paneles",
            "Un valor bajo deja ver más del juego detrás de F9, F10 y los avisos. El texto sigue siendo opaco.",
        ),
        "perf_alerts" => (
            "Avisos de rendimiento",
            "En automático se muestran avisos si la memoria o la compilación afectan a los FPS. Siempre muestra el límite actual de rendimiento. F11 oculta los avisos.",
        ),
        "scaling_mode" => (
            "Escala de renderizado",
            "Fracción de la resolución de salida que usa el juego con TAAU. Al activar otro reescalador se aplica la escala de ese modo.",
        ),
        "taa" => (
            "Suavizado temporal",
            "Combina información de varios fotogramas para suavizar los bordes. El valor 0 lo desactiva y 1 es el valor original.",
        ),
        "motion_blur" => (
            "Desenfoque de movimiento",
            "Difumina los objetos que se mueven deprisa al desplazar la cámara o recorrer el escenario.",
        ),
        "motion_blur_limit" => (
            "Límite de desenfoque",
            "Longitud máxima de la estela que deja un objeto en movimiento. El valor inicial es 16.",
        ),
        "motion_blur_scale" => (
            "Intensidad de desenfoque",
            "Multiplica la longitud de las estelas en movimiento. El valor 1 mantiene la intensidad original.",
        ),
        "gamma" => ("Gamma", "Controla el brillo de los tonos medios. Los valores altos oscurecen la imagen."),
        "sync_interval" => (
            "Intervalo de sincronización",
            "Indica cuántos refrescos de pantalla dura cada fotograma. Solo fija la frecuencia si el límite de FPS está a cero.",
        ),
        "left_stick_sensitivity" => (
            "Sensibilidad del stick izquierdo",
            "Por debajo del 100 %, incluso al inclinarlo a fondo se reduce el movimiento del personaje y el giro del vehículo.",
        ),
        "left_stick_curve" => (
            "Curva del stick izquierdo",
            "La curva cuadrática suaviza los movimientos pequeños y mantiene el recorrido máximo al inclinar el stick a fondo.",
        ),
        "right_stick_sensitivity" => (
            "Sensibilidad del stick derecho",
            "Por debajo del 100 % la cámara gira más despacio incluso al inclinar el stick a fondo.",
        ),
        "right_stick_curve" => (
            "Curva del stick derecho",
            "La curva cuadrática permite mover la cámara con más precisión cerca del centro sin reducir el giro máximo.",
        ),
        "desired_fps" => (
            "Objetivo de FPS del motor",
            "Es un segundo valor de FPS. Se desconoce si el juego lo utiliza. Para fijar el límite habitual usa Pantalla.",
        ),
        "directional_shadow_quality" => {
            ("Sombras del sol", "Ajusta la definición de las sombras que proyecta la luz solar.")
        }
        "global_illumination_quality" => (
            "Iluminación global",
            "Ajusta la calidad de la luz que rebota en las superficies e ilumina zonas en sombra.",
        ),
        "graphics_quality_preset" => (
            "Perfil gráfico del motor",
            "Identificador interno del perfil de calidad. Se desconoce si el juego lo utiliza.",
        ),
        "lighting_quality" => ("Iluminación", "Ajusta la calidad de las fuentes de luz de la escena."),
        "local_shadow_quality" => (
            "Sombras de luces cercanas",
            "Controla el detalle de las sombras que proyectan focos, farolas y otras luces próximas.",
        ),
        "mirror_quality" => ("Espejos", "Ajusta la calidad de las imágenes que se reflejan en los espejos."),
        "particle_quality" => ("Partículas", "Cambia la calidad de efectos como el humo, las chispas y el polvo."),
        "reflection_quality" => {
            ("Reflejos", "Controla el detalle de las imágenes reflejadas en las superficies del escenario.")
        }
        "subsurface_scatter_quality" => (
            "Luz bajo la superficie",
            "Simula cómo se dispersa la luz justo bajo superficies translúcidas como la piel.",
        ),
        "tessellation" => (
            "Teselación",
            "Controla cuánto se subdividen las superficies para representar formas con más detalle geométrico.",
        ),
        "texture_quality" => (
            "Texturas del motor",
            "Calidad interna de las texturas. Se desconoce si el juego usa este valor. Para reducir el uso de VRAM cambia la calidad de texturas en Gráficos.",
        ),
        "volumetrics_quality" => (
            "Niebla y haces de luz",
            "Ajusta la calidad de los efectos volumétricos que hacen visible la luz en el aire.",
        ),
        "water_quality" => ("Agua", "Controla la calidad general del agua en la escena."),
        "async_compute_enabled" => {
            ("Cómputo asíncrono", "Permite que el juego envíe cálculos a una cola independiente de la GPU.")
        }
        "alpha_transmission" => (
            "Luz a través de hojas y telas",
            "Controla la calidad de la luz que atraviesa materiales finos como la tela o las hojas.",
        ),
        "bvh_quality" => (
            "Detalle del trazado de rayos",
            "Ajusta la precisión de las estructuras que usa el motor para localizar las superficies con las que se cruza cada rayo.",
        ),
        "damage_models_enabled" => {
            ("Modelos de daños", "Muestra los cambios de forma que sufren los vehículos y objetos al recibir daños.")
        }
        "decal_quality" => (
            "Marcas en superficies",
            "Ajusta el detalle de las marcas superpuestas al escenario, como huellas e impactos.",
        ),
        "decoration_resolution_shift" => (
            "Texturas decorativas",
            "Elige qué fracción de la resolución original conservan las texturas de los elementos decorativos.",
        ),
        "deepsurface_quality" => (
            "Nieve, barro y arena",
            "Controla el detalle de las superficies que se deforman al pisarlas o circular sobre ellas.",
        ),
        "directional_screen_space_shadow_quality" => (
            "Sombras solares en pantalla",
            "Ajusta las sombras solares que se calculan con la información visible en pantalla.",
        ),
        "fur_display_quality" => ("Pelaje", "Regula el detalle con el que se dibuja el pelaje."),
        "grass_lod" => ("Distancia de la hierba", "Determina hasta dónde conserva su detalle la hierba."),
        "hair_gpu_memory_budget" => (
            "Memoria para el cabello",
            "Cantidad de memoria gráfica que el motor reserva para representar el cabello.",
        ),
        "hair_simulation_quality" => {
            ("Movimiento del cabello", "Ajusta el detalle de la simulación del cabello en movimiento.")
        }
        "lod_scale" => (
            "Distancia de los objetos",
            "Determina hasta qué distancia se muestran las versiones detalladas de los objetos.",
        ),
        "tex_lod_scale_global" => (
            "Distancia de las texturas",
            "Ajusta la distancia general a la que las texturas pasan a versiones de menor resolución.",
        ),
        "tex_lod_scale_mat_high" => (
            "Materiales de detalle alto",
            "Determina hasta dónde conservan su nitidez las texturas de materiales con mucho detalle.",
        ),
        "tex_lod_scale_mat_med" => (
            "Materiales de detalle medio",
            "Controla a qué distancia pierden definición las texturas de materiales de detalle medio.",
        ),
        "tex_lod_scale_mat_low" => (
            "Materiales de detalle bajo",
            "Controla a qué distancia pierden definición las texturas de materiales de detalle bajo.",
        ),
        "tex_lod_scale_buildings" => (
            "Texturas de edificios",
            "Ajusta la distancia a la que fachadas y edificios pasan a usar texturas menos detalladas.",
        ),
        "tex_lod_scale_objects" => {
            ("Texturas de objetos", "Determina hasta dónde se ven nítidas las texturas de los objetos.")
        }
        "tex_lod_scale_hd" => (
            "Texturas de modelos detallados",
            "Ajusta la distancia a la que los modelos de alta definición cambian a texturas más simples.",
        ),
        "tex_lod_scale_orphan_hd" => (
            "Texturas de modelos aislados",
            "Ajusta la distancia de detalle de las texturas en modelos de alta definición que no dependen de otro modelo.",
        ),
        "tex_lod_scale_lod" => (
            "Texturas de modelos lejanos",
            "Determina hasta dónde conservan el detalle las texturas de los modelos que representan objetos lejanos.",
        ),
        "tex_lod_scale_slod1" => (
            "Texturas lejanas de nivel 1",
            "Ajusta la distancia de detalle de las texturas en el primer nivel de modelos lejanos.",
        ),
        "tex_lod_scale_slod2" => (
            "Texturas lejanas de nivel 2",
            "Ajusta la distancia de detalle de las texturas en el segundo nivel de modelos lejanos.",
        ),
        "tex_lod_scale_slod3" => (
            "Texturas lejanas de nivel 3",
            "Ajusta la distancia de detalle de las texturas en el tercer nivel de modelos lejanos.",
        ),
        "tex_lod_scale_slod4" => (
            "Texturas lejanas de nivel 4",
            "Ajusta la distancia de detalle de las texturas en el cuarto nivel de modelos lejanos.",
        ),
        "small_cull_threshold" => (
            "Umbral de objetos pequeños",
            "Oculta los objetos que ocupan menos de este tamaño en pantalla. Un valor bajo mantiene más objetos visibles.",
        ),
        "max_tex_upgrades_per_frame" => (
            "Mejoras de textura por fotograma",
            "Limita cuántas texturas pueden cambiar a una versión más detallada en un mismo fotograma.",
        ),
        "texture_streaming_quality" => (
            "Carga de texturas",
            "Controla la calidad con la que se cargan y renuevan las texturas al recorrer el mundo.",
        ),
        "lens_flares_screen_res_div_exponent" => (
            "Resolución de destellos",
            "Elige la resolución de los destellos de lente como fracción del tamaño de la pantalla.",
        ),
        "ped_max_texture_quality" => {
            ("Texturas de personajes", "Fija la calidad máxima de las texturas que se aplican a las personas.")
        }
        "ped_prop_max_texture_quality" => (
            "Texturas de accesorios",
            "Fija la calidad máxima de las texturas de accesorios que llevan los personajes.",
        ),
        "pom_quality" => (
            "Relieve de superficies",
            "Ajusta el efecto de profundidad que hace parecer rugosas o irregulares las texturas planas.",
        ),
        "rt_directional_shadows" => (
            "Sombras solares con rayos",
            "Controla la calidad de las sombras solares calculadas mediante trazado de rayos.",
        ),
        "rt_local_shadows" => (
            "Sombras locales con rayos",
            "Controla las sombras que el trazado de rayos calcula para las luces cercanas.",
        ),
        "rt_lod_light_shadows" => (
            "Luces lejanas con rayos",
            "Usa trazado de rayos para calcular las sombras que proyectan las luces distantes.",
        ),
        "rt_dynamic_shadows" => {
            ("Sombras móviles con rayos", "Usa trazado de rayos para las sombras de objetos en movimiento.")
        }
        "shadow_alpha_shadow_quality" => (
            "Sombras de transparencias",
            "Ajusta la calidad de las sombras de materiales que dejan pasar parte de la luz.",
        ),
        "shadow_alpha_tinted_shadows" => {
            ("Sombras con color", "Permite que los materiales transparentes tiñan las sombras que proyectan.")
        }
        "shadow_grass_shadows" => {
            ("Sombras de la hierba", "Controla el detalle de las sombras que proyecta la hierba.")
        }
        "shadow_long_shadows" => (
            "Sombras alargadas",
            "Permite que los objetos proyecten sombras largas cuando la luz incide en ángulo bajo.",
        ),
        "shadow_particle_shadows" => {
            ("Sombras de partículas", "Permite que las partículas también proyecten sombras.")
        }
        "shadow_soft_shadows" => {
            ("Suavidad de las sombras", "Regula la calidad del difuminado en los bordes de las sombras.")
        }
        "sharpen_intensity" => (
            "Nitidez del motor",
            "Intensidad de un filtro adicional de nitidez. Se desconoce si el juego aplica este valor.",
        ),
        "ssro_sample_count" => (
            "Muestras de reflejos y sombras",
            "Número de muestras de pantalla que se usan para calcular reflejos y zonas donde la luz queda bloqueada.",
        ),
        "transfer_queues_enabled" => (
            "Colas de transferencia",
            "Permite que las transferencias de datos utilicen colas independientes de la GPU.",
        ),
        "tree_quality" => ("Árboles", "Controla el detalle de los árboles del escenario."),
        "tree_tessellation_enabled" => (
            "Geometría de los árboles",
            "Subdivide las superficies de los árboles para representar formas más precisas.",
        ),
        "imposter_quality" => (
            "Siluetas lejanas",
            "Ajusta la calidad de las imágenes planas que sustituyen a los objetos tridimensionales a gran distancia.",
        ),
        "vehicle_lod_bias" => (
            "Detalle de vehículos",
            "Modifica el nivel de detalle que el motor elige para los vehículos según la distancia.",
        ),
        "vehicle_max_texture_quality" => {
            ("Texturas de vehículos", "Fija la calidad máxima de las texturas de los vehículos.")
        }
        "vehicle_hd_count" => (
            "Vehículos en alta definición",
            "Limita cuántos vehículos se pueden mostrar a la vez con el mayor nivel de detalle.",
        ),
        "volumetrics_lighting_quality" => (
            "Iluminación de la niebla",
            "Ajusta el detalle de la luz que atraviesa la niebla y otros efectos suspendidos en el aire.",
        ),
        "volumetrics_raymarch_resolution_unclamped" => (
            "Niebla sin límite de resolución",
            "Elimina el límite de resolución al calcular el recorrido de la luz a través de la niebla.",
        ),
        "water_lighting_quality" => {
            ("Iluminación del agua", "Controla la calidad de la luz que recibe la superficie del agua.")
        }
        "water_reflection_res_x" => {
            ("Ancho del reflejo en el agua", "Fija el ancho en píxeles de la imagen reflejada en el agua.")
        }
        "water_reflection_res_y" => {
            ("Alto del reflejo en el agua", "Fija la altura en píxeles de la imagen reflejada en el agua.")
        }
        "water_reflection_ssr" => (
            "Reflejos en el agua en pantalla",
            "Usa la información visible en pantalla para dibujar los reflejos sobre el agua.",
        ),
        "water_simulation_quality" => {
            ("Movimiento del agua", "Regula la precisión de la simulación del agua en movimiento.")
        }
        "water_surface_wave_sim_quality" => ("Oleaje", "Controla el detalle de las olas en la superficie del agua."),
        "water_tessellation_quality" => {
            ("Geometría del agua", "Ajusta cuánto se subdivide la superficie del agua para dar forma al oleaje.")
        }
        "weapon_max_texture_quality" => ("Texturas de armas", "Fija la calidad máxima de las texturas de las armas."),
        "world_height_shadow_quality" => {
            ("Sombras del terreno", "Ajusta las sombras calculadas a partir de la altura del terreno.")
        }
        "map_msaa" => ("Suavizado del mapa", "Usa varias muestras por píxel para suavizar los bordes en el mapa."),
        "vrs_enabled" => (
            "Sombreado variable",
            "Permite que la GPU sombree distintas zonas de la imagen con niveles de detalle diferentes.",
        ),
        "timecycle_quality" => {
            ("Hora del día", "Ajusta la calidad de la iluminación y de otros efectos que cambian según la hora.")
        }
        "manual_mip_bias" => (
            "Sesgo de detalle de texturas",
            "Los valores negativos muestran texturas más nítidas y los positivos las suavizan. Una nitidez excesiva puede provocar parpadeos.",
        ),
        _ => return None,
    })
}

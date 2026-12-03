# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# Cadenas del framework teksilo-widgets — traducción al español (España).
#
# Solo en tiempo de ejecución: las aplicaciones que registran esta
# configuración regional mediante
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# obtienen estas traducciones junto a en-US. Las claves que falten en
# es-ES recurren al original en-US a través de la cadena de reserva
# manual de `I18nManager::resolve_widget` (anulación de la aplicación
# activa → framework activo → origen de la anulación de la aplicación →
# origen del framework → marcador de la clave). Se trata de la reserva
# propia de teksilo-i18n, no de la reserva por clave integrada en
# `fluent-bundle`: cada `FluentBundle` se construye con una sola
# configuración regional en su cadena, y la búsqueda multilingüe se
# resuelve en la capa `I18nManager`.

a11y-status-bar-name = Estado
a11y-snackbar-name = Notificación
a11y-language-switcher-name = Idioma
a11y-splitter-divider-name = Separador de paneles
a11y-splitter-pane = Panel
a11y-splitter-collapsed = Contraído
a11y-splitter-expanded = Expandido
a11y-breadcrumb-current-page-value = página actual
toolbar-more = Más
a11y-title-bar-name = Barra de título de la ventana
a11y-window-controls-name = Controles de la ventana
a11y-window-minimize-name = Minimizar
a11y-window-maximize-name = Maximizar
a11y-window-restore-name = Restaurar
a11y-window-close-name = Cerrar
a11y-stepper-indicator-strip-name = Pasos
a11y-stepper-step-announcement = Paso { $n } de { $total }, { $title }
a11y-stepper-content-name = Contenido del paso
tab-close-tooltip = Cerrar pestaña
notifications-title = Notificaciones
notifications-empty = No hay notificaciones
notifications-mark-all-read = Marcar todo como leído
notifications-clear = Borrar todo
notifications-filter-placeholder = Buscar notificaciones
notifications-bucket-today = Hoy
notifications-bucket-yesterday = Ayer
notifications-bucket-this-week = Esta semana
notifications-bucket-earlier = Anteriores
notifications-archive-replay-disabled = (ya no está disponible)
a11y-shortcut-settings-name = Configuración de atajos de teclado

# MessageBox — botones estándar y divulgación de los detalles.
messagebox-btn-close = Cerrar
messagebox-btn-yes = Sí
messagebox-btn-no = No
messagebox-btn-yes-to-all = Sí a todo
messagebox-btn-no-to-all = No a todo
messagebox-btn-save = Guardar
messagebox-btn-save-all = Guardar todo
messagebox-btn-discard = Descartar
messagebox-btn-apply = Aplicar
messagebox-btn-reset = Restablecer
messagebox-btn-restore-defaults = Restaurar valores predeterminados
messagebox-btn-abort = Anular
messagebox-btn-retry = Reintentar
messagebox-btn-ignore = Omitir
messagebox-btn-open = Abrir
messagebox-btn-help = Ayuda
messagebox-show-details = Mostrar detalles

# Widget PrivacySettings. Consulte
# crates/teksilo-widgets/src/privacy_settings.rs. Información del art. 13
# del RGPD y botones de acción. Las claves con parámetros usan la
# sintaxis Fluent { $nombre }.
privacy-not-configured = La telemetría no está configurada para esta aplicación.
privacy-a11y-group-name = Configuración de privacidad y telemetría
privacy-heading = Privacidad y telemetría
privacy-notice-controller = Los datos son tratados por { $processor }; el encargado del tratamiento técnico es { $adapter } (punto de conexión: { $endpoint }).
privacy-notice-purposes = Finalidades: mejorar la aplicación — qué funciones se utilizan, dónde se concentran los errores, en qué plataformas se ejecuta. No se recoge el contenido de los documentos, ni el portapapeles, ni las pulsaciones de teclas, ni capturas de pantalla.
privacy-notice-lawful-anonymous = Base jurídica: nuestro interés legítimo en la mejora del producto (RGPD art. 6(1)(f); exención de la CNIL para la medición de audiencia).
privacy-notice-lawful-pseudonymous = Base jurídica: su consentimiento explícito (RGPD art. 6(1)(a)).
privacy-notice-retention =
    { $days ->
        [one] Conservación: los datos del servidor se conservan un máximo de 1 día.
       *[other] Conservación: los datos del servidor se conservan un máximo de { $days } días.
    }
privacy-notice-withdrawal-right = Derecho a retirar el consentimiento: puede desactivar en cualquier momento cualquiera de las opciones siguientes, pulsar «Retirar el consentimiento» para detener toda la recogida o, en modo seudónimo, «Suprimir mis datos» para eliminar los registros del servidor.
privacy-notice-policy-link = Política de privacidad completa: { $url }

privacy-scope-section-heading = ¿Qué puede compartir la aplicación?
privacy-scope-anonymous-metrics-label = Métricas de uso anónimas
privacy-scope-anonymous-metrics-description = Recuento de los botones, elementos de menú y atajos utilizados, además de la versión de la aplicación y el sistema operativo.
privacy-scope-crash-reports-label = Informes de fallos
privacy-scope-crash-reports-description = Trazas de la pila y metadatos del proceso cuando la aplicación falla. Sin contenido de los documentos ni rutas de archivo.
privacy-scope-feature-flags-label = Indicadores de funciones
privacy-scope-feature-flags-description = Permite que la aplicación reciba actualizaciones de los indicadores de funciones (por ejemplo, el despliegue gradual de nuevas herramientas).

privacy-btn-reject-all = Rechazar todo
privacy-btn-accept-all = Aceptar todo
privacy-btn-erase = Suprimir mis datos
privacy-btn-erase-tooltip = Solicita al servidor que elimine todos los eventos registrados para esta instalación y, a continuación, retira el consentimiento localmente.
privacy-btn-fetch = Obtener mis datos
privacy-btn-fetch-tooltip = Recupera todos los eventos que el servidor ha registrado con su identificador de instalación. Puede guardar el resultado en formato JSON.
privacy-btn-withdraw = Retirar el consentimiento
privacy-btn-withdraw-tooltip = Detiene la recogida de nuevos datos. Los datos ya registrados en el servidor se conservan: utilice antes «Suprimir mis datos» si desea eliminarlos.
privacy-btn-switch-to-anonymous = Cambiar al modo anónimo
privacy-btn-switch-to-pseudonymous = Cambiar al modo seudónimo

privacy-identity-heading = Sus datos en el servidor
privacy-identity-install-id = Identificador de instalación: { $id }
privacy-identity-retention =
    { $days ->
        [one] El servidor conserva sus registros un máximo de 1 día.
       *[other] El servidor conserva sus registros un máximo de { $days } días.
    }

privacy-mode-heading = Modo de privacidad
privacy-mode-current-anonymous = Actualmente: anónimo (sin identificador de instalación)
privacy-mode-current-pseudonymous = Actualmente: seudónimo (con identificador de instalación)
privacy-mode-blurb-anonymous = El modo anónimo no transmite ningún identificador por dispositivo. Al cambiar se suprimirán sus registros del servidor y se descartará el UUID de instalación local; esta acción no se puede deshacer.
privacy-mode-blurb-pseudonymous = El modo seudónimo genera un UUID de instalación aleatorio. Podrá obtener o suprimir sus registros del servidor. Requiere un consentimiento explícito y se le vuelve a preguntar al cambiar.

privacy-confirm-mode-switch-title = ¿Cambiar el modo de privacidad?
privacy-confirm-mode-switch-leaving-pseudonymous = Esta acción pedirá al servidor que suprima todos los eventos registrados con su identificador de instalación, descartará el UUID de instalación local, restablecerá su decisión sobre el consentimiento y cambiará el modo de privacidad. ¿Desea continuar?
privacy-confirm-mode-switch-leaving-anonymous = Esta acción restablecerá su decisión sobre el consentimiento y cambiará el modo de privacidad. Se le volverá a preguntar antes de recoger cualquier dato nuevo. ¿Desea continuar?
privacy-confirm-erase-title = ¿Suprimir sus datos?
privacy-confirm-erase-text = Esta acción envía una solicitud de supresión de todos los eventos registrados con su identificador de instalación, descarta lo que aún quede almacenado localmente en el búfer y retira el consentimiento para que no se recoja ningún dato más. La acción no se puede deshacer.
privacy-confirm-withdraw-title = ¿Retirar el consentimiento?
privacy-confirm-withdraw-text = No se recogerá ningún evento de análisis más desde esta aplicación. Los datos ya registrados en el servidor se conservan: utilice «Suprimir mis datos» antes de retirar el consentimiento si desea eliminarlos también.

privacy-fetch-success-title = Sus datos en el servidor
privacy-fetch-success-text = Eventos recuperados para esta instalación: { $count }.
privacy-fetch-saved-to = Guardado en: { $path }
privacy-fetch-write-error = No se pudo escribir el archivo { $path }: { $error }
privacy-fetch-error-title = No se pudieron obtener sus datos

privacy-inspect-title = Inspeccionar los datos enviados (eventos en el búfer: { $count })
privacy-inspect-empty = Todavía no se ha emitido ningún evento en esta sesión. Pruebe a interactuar con la aplicación: los clics, los menús y los atajos pasan todos por aquí.
privacy-inspect-summary = Eventos mostrados, del más reciente al más antiguo: { $count }.

# Widget ThemeSwitcher. Consulte crates/teksilo-widgets/src/theme_switcher.rs.
theme-switcher-label = Tema
theme-switcher-light = Claro
theme-switcher-dark = Oscuro
theme-switcher-system = Sistema

# Widget FontPicker. Consulte crates/teksilo-widgets/src/font_picker.rs.
font-picker-label = Fuente
font-picker-placeholder = Seleccione una fuente…

# Notificación de fallo al escribir la configuración. Consulte en-US.ftl
# para el contexto completo (la lanza
# ToastRegistry::show_settings_write_failed a través de
# teksilo::install_toast).
settings-write-failed-toast-title = No se pudo guardar la configuración
settings-write-failed-toast-body = No se pudo guardar { $file } (intentos: { $attempts }); cambios en cola descartados: { $dropped }. { $message }

# Menú de ventana de reserva, abierto al hacer clic con el botón derecho
# en una TitleBar personalizada allí donde el sistema no ofrece ninguno
# (X11). Consulte en-US.ftl para el contexto completo y
# crates/teksilo-widgets/src/title_bar/window_menu.rs.
window-menu-restore = Restaurar
window-menu-maximize = Maximizar
window-menu-minimize = Minimizar
window-menu-close = Cerrar

# Despliegue del cuerpo de una notificación. Consulte en-US.ftl para el
# contexto completo y crates/teksilo-widgets/src/toast/body.rs.
toast-show-more = Mostrar más
toast-show-less = Mostrar menos
toast-copy-body = Copiar
toast-body-copied = Copiado

# Paleta de comandos. Consulte en-US.ftl para el contexto completo y
# crates/teksilo-widgets/src/command_palette.rs.
command-palette-placeholder = Escriba un comando
command-palette-empty = No hay comandos coincidentes
command-palette-category = { $category }:
command-palette-title = Paleta de comandos
command-palette-result-count =
    { $count ->
        [0] No hay comandos coincidentes
        [one] 1 comando
        [many] { $count } de comandos
       *[other] { $count } comandos
    }

# Cuadrícula de mosaicos. Consulte en-US.ftl para el contexto completo y
# crates/teksilo-widgets/src/grid_view/selection_count.rs.
grid-view-selection-count =
    { $count ->
        [0] Ningún elemento seleccionado
        [one] 1 elemento seleccionado
        [many] { $count } de elementos seleccionados
       *[other] { $count } elementos seleccionados
    }

grid-view-detail-name = Detalles del elemento { $position }

list-view-row-actions-hint = Pulse { $enter } para editar la fila. { $exit } vuelve a la lista.

shortcut-settings-uncategorized = General
shortcut-settings-search-placeholder = Buscar comandos o teclas
shortcut-settings-search-label = Buscar atajos
shortcut-settings-find-by-keys = Buscar por teclas
shortcut-settings-find-hint = Pulsa las teclas que buscas. { $escape } termina.
shortcut-settings-modified-only = Solo modificados
shortcut-settings-reset-all = Restablecer todo…
shortcut-settings-reset-all-prompt = ¿Restablecer todos los atajos a sus valores predeterminados?
shortcut-settings-reset-all-confirm = Restablecer todo
shortcut-settings-cancel = Cancelar
shortcut-settings-reassign = Reasignar
shortcut-settings-reset = Restablecer valor predeterminado
shortcut-settings-add-alternative = Añadir un atajo alternativo
shortcut-settings-not-set = Sin asignar
shortcut-settings-recording = Pulsa las teclas…
shortcut-settings-recording-hint = Pulsa el nuevo atajo. { $escape } cancela, { $delete } lo quita.
shortcut-settings-conflict = { $chord } ya lo usa { $command }.
shortcut-settings-needs-modifier = { $chord } necesita un modificador: añade { $first } o { $second }.
shortcut-settings-reserved = { $chord } está reservado y no se puede asignar.
shortcut-settings-unusable = { $chord } no se puede usar como atajo.
shortcut-settings-empty = No hay atajos que mostrar.
shortcut-settings-no-match = Ningún atajo coincide con «{ $query }».
shortcut-settings-no-chord-match = Ningún atajo usa { $chord }.
shortcut-settings-none-modified = No se ha cambiado ningún atajo.
a11y-shortcut-settings-primary = { $command }: { $chord }
a11y-shortcut-settings-primary-unset = { $command }: sin atajo
a11y-shortcut-settings-alternative = { $command }, alternativo: { $chord }
a11y-shortcut-settings-add-alternative = { $command }: añadir un atajo alternativo
a11y-shortcut-settings-reset = Restablecer { $command } a su valor predeterminado
a11y-shortcut-settings-recording = Grabando un atajo para { $command }
a11y-shortcut-settings-modified = Cambiado respecto al valor predeterminado.
a11y-shortcut-settings-removed-from = { $chord } quitado de { $command }.
a11y-shortcut-settings-reset-all-done = Todos los atajos han vuelto a sus valores predeterminados.
a11y-shortcut-settings-find-result =
    { $count ->
        [0] Ningún atajo usa { $chord }.
        [one] Un atajo usa { $chord }.
       *[other] { $count } atajos usan { $chord }.
    }

# DockingLayout side regions (crates/teksilo-widgets/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Panel izquierdo
dock-side-right = Panel derecho
dock-side-top = Panel superior
dock-side-bottom = Panel inferior
dock-centre = Área principal
dock-rail-left = Barra de actividad izquierda
dock-rail-right = Barra de actividad derecha
dock-rail-top = Barra de actividad superior
dock-rail-bottom = Barra de actividad inferior
dock-rail-actions-left =
    { $placement ->
        [start] Barra de actividad izquierda: acciones (arriba)
        [pinned] Barra de actividad izquierda: acciones (abajo)
       *[end] Barra de actividad izquierda: acciones
    }
dock-rail-actions-right =
    { $placement ->
        [start] Barra de actividad derecha: acciones (arriba)
        [pinned] Barra de actividad derecha: acciones (abajo)
       *[end] Barra de actividad derecha: acciones
    }
dock-rail-actions-top =
    { $placement ->
        [start] Barra de actividad superior: acciones (arriba)
        [pinned] Barra de actividad superior: acciones (abajo)
       *[end] Barra de actividad superior: acciones
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Barra de actividad inferior: acciones (arriba)
        [pinned] Barra de actividad inferior: acciones (abajo)
       *[end] Barra de actividad inferior: acciones
    }
dock-rail-named = Barra de actividad «{ $label }»
dock-rail-actions-named =
    { $placement ->
        [start] Barra de actividad «{ $label }»: acciones (arriba)
        [pinned] Barra de actividad «{ $label }»: acciones (abajo)
       *[end] Barra de actividad «{ $label }»: acciones
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Izquierda
dock-move-right = Derecha
dock-move-top = Arriba
dock-move-bottom = Abajo
dock-actions-name = Acciones: { $title }
dock-more-actions-name = Más acciones: { $title }
dock-hide-activity = Ocultar «{ $name }»
dock-move-to = Mover a
dock-move-to-new-activity = Mover a una nueva actividad
dock-move-to-side = Mover a un lado
dock-activity-bar-size = Tamaño de la barra de actividad
dock-tab-size = Tamaño de las pestañas
dock-size-default = Predeterminado
dock-size-compact = Compacto
dock-size-icon-label = Icono y etiqueta
dock-display-text = Texto
dock-display-icon = Icono
dock-display-icon-text = Icono y texto
dock-fallback-title = Panel
dock-hidden-activities = Actividades ocultas
dock-drop-here = Suelte un panel aquí
dock-missing-content = (contenido ausente)
dock-more-panels = Otros paneles
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Desplazar las pestañas a la izquierda
tab-bar-scroll-right = Desplazar las pestañas a la derecha
tab-bar-scroll-up = Desplazar las pestañas hacia arriba
tab-bar-scroll-down = Desplazar las pestañas hacia abajo
tab-bar-show-all = Mostrar todas las pestañas
# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Gráfico de barras, { $series ->
        [one] { $series } serie
       *[other] { $series } series
    }, { $categories ->
        [one] { $categories } categoría
       *[other] { $categories } categorías
    }
chart-line-summary =
    Gráfico de líneas, { $series ->
        [one] { $series } serie
       *[other] { $series } series
    }
chart-pie-summary =
    Gráfico circular, { $slices ->
        [one] { $slices } sector
       *[other] { $slices } sectores
    }
chart-legend-name = Leyenda del gráfico

data-view-move-submenu = Mover
data-view-move-up = Mover arriba
data-view-move-down = Mover abajo
data-view-move-to-top = Mover al principio
data-view-move-to-bottom = Mover al final
data-view-move-left = Mover a la izquierda
data-view-move-right = Mover a la derecha
data-view-move-to-start = Mover al inicio
data-view-move-to-end = Mover al final
data-view-move-into-previous = Mover dentro del anterior
data-view-move-out-one-level = Subir un nivel
a11y-data-view-moved-to-position = { $name } movido a la posición { $position } de { $count }
a11y-data-view-moved-to-position-unnamed = Movido a la posición { $position } de { $count }
a11y-data-view-moved-to-level = { $name } movido al nivel { $level }
a11y-data-view-moved-to-level-unnamed = Movido al nivel { $level }

table-header-filter-trigger = Filtrar { $column }

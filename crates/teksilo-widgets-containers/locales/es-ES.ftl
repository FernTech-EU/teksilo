# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the Spanish messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/es-ES.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = Estado
a11y-splitter-divider-name = Separador de paneles
a11y-splitter-pane = Panel
a11y-splitter-collapsed = Contraído
a11y-splitter-expanded = Expandido
toolbar-more = Más
a11y-title-bar-name = Barra de título de la ventana
a11y-window-controls-name = Controles de la ventana
a11y-window-minimize-name = Minimizar
a11y-window-maximize-name = Maximizar
a11y-window-restore-name = Restaurar
a11y-window-close-name = Cerrar
tab-close-tooltip = Cerrar pestaña

# Menú de ventana de reserva, abierto al hacer clic con el botón derecho
# en una TitleBar personalizada allí donde el sistema no ofrece ninguno
# (X11). Consulte en-US.ftl para el contexto completo y
# crates/teksilo-widgets-containers/src/title_bar/window_menu.rs.
window-menu-restore = Restaurar
window-menu-maximize = Maximizar
window-menu-minimize = Minimizar
window-menu-close = Cerrar

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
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

# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets-containers: the Portuguese (European) messages of the widgets in this crate.
# teksilo_widgets::framework_locales() registers them with the rest of the
# framework bundle; the header of crates/teksilo-widgets/locales/pt-PT.ftl says
# how an application registers and overrides it.

a11y-status-bar-name = Estado
a11y-splitter-divider-name = Divisória de painéis
a11y-splitter-pane = Painel
a11y-splitter-collapsed = Recolhido
a11y-splitter-expanded = Expandido
toolbar-more = Mais
a11y-title-bar-name = Barra de título da janela
a11y-window-controls-name = Controlos da janela
a11y-window-minimize-name = Minimizar
a11y-window-maximize-name = Maximizar
a11y-window-restore-name = Restaurar
a11y-window-close-name = Fechar
tab-close-tooltip = Fechar separador

# Menu de janela de recurso, aberto com o botão direito numa TitleBar
# personalizada nas plataformas sem menu de janela do sistema (X11). Ver
# en-US.ftl para o contexto completo e
# crates/teksilo-widgets-containers/src/title_bar/window_menu.rs.
window-menu-restore = Restaurar
window-menu-maximize = Maximizar
window-menu-minimize = Minimizar
window-menu-close = Fechar

# DockingLayout side regions (crates/teksilo-widgets-containers/src/docking/a11y.rs):
# named for where the side is on screen, mirrored in right-to-left.
dock-side-left = Painel esquerdo
dock-side-right = Painel direito
dock-side-top = Painel superior
dock-side-bottom = Painel inferior
dock-centre = Área principal
dock-rail-left = Barra de atividade esquerda
dock-rail-right = Barra de atividade direita
dock-rail-top = Barra de atividade superior
dock-rail-bottom = Barra de atividade inferior
dock-rail-actions-left =
    { $placement ->
        [start] Barra de atividade esquerda: ações (em cima)
        [pinned] Barra de atividade esquerda: ações (em baixo)
       *[end] Barra de atividade esquerda: ações
    }
dock-rail-actions-right =
    { $placement ->
        [start] Barra de atividade direita: ações (em cima)
        [pinned] Barra de atividade direita: ações (em baixo)
       *[end] Barra de atividade direita: ações
    }
dock-rail-actions-top =
    { $placement ->
        [start] Barra de atividade superior: ações (em cima)
        [pinned] Barra de atividade superior: ações (em baixo)
       *[end] Barra de atividade superior: ações
    }
dock-rail-actions-bottom =
    { $placement ->
        [start] Barra de atividade inferior: ações (em cima)
        [pinned] Barra de atividade inferior: ações (em baixo)
       *[end] Barra de atividade inferior: ações
    }
dock-rail-named = Barra de atividade «{ $label }»
dock-rail-actions-named =
    { $placement ->
        [start] Barra de atividade «{ $label }»: ações (em cima)
        [pinned] Barra de atividade «{ $label }»: ações (em baixo)
       *[end] Barra de atividade «{ $label }»: ações
    }
# DockingLayout menus and dock headers (docking/context_menu.rs, panel.rs, activity_bar.rs).
dock-move-left = Esquerda
dock-move-right = Direita
dock-move-top = Em cima
dock-move-bottom = Em baixo
dock-actions-name = Ações: { $title }
dock-more-actions-name = Mais ações: { $title }
dock-hide-activity = Ocultar «{ $name }»
dock-move-to = Mover para
dock-move-to-new-activity = Mover para uma nova atividade
dock-move-to-side = Mover para um lado
dock-activity-bar-size = Tamanho da barra de atividade
dock-tab-size = Tamanho dos separadores
dock-size-default = Predefinido
dock-size-compact = Compacto
dock-size-icon-label = Ícone e etiqueta
dock-display-text = Texto
dock-display-icon = Ícone
dock-display-icon-text = Ícone e texto
dock-fallback-title = Painel
dock-hidden-activities = Atividades ocultas
dock-drop-here = Largue um painel aqui
dock-missing-content = (conteúdo em falta)
dock-more-panels = Outros painéis
# SplitButton and TabBar (split_button.rs, tab_widget/bar.rs).
tab-bar-scroll-left = Deslocar os separadores para a esquerda
tab-bar-scroll-right = Deslocar os separadores para a direita
tab-bar-scroll-up = Deslocar os separadores para cima
tab-bar-scroll-down = Deslocar os separadores para baixo
tab-bar-show-all = Mostrar todos os separadores

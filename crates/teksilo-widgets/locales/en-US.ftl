# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

# teksilo-widgets framework strings.
#
# The framework bundle holds the English source-language messages for
# framework-internal user-facing strings: accessibility names, descriptions,
# and similar labels that originate in the widgets' source code rather than
# in application code. Each teksilo-widgets-* crate owns the messages of its
# widgets, in its own locales/ directory; this file holds the rest, the
# teksilo-charts keys below. `framework_locales()` joins them all.
#
# The proc macro `tr_widget!` (exported from `teksilo-i18n-macros` and
# re-exported via `teksilo-i18n::tr_widget`) validates every invocation in a
# widget crate's source against that crate's en-US.ftl at compile time.
#
# At runtime, applications opt into the framework bundle via
# `I18nConfig::framework_locales(teksilo_widgets::framework_locales())`
# on the builder chain. This is **not** automatic — teksilo-app is
# deliberately widget-agnostic, so each application that uses
# teksilo-widgets must register the bundle explicitly. Applications that
# don't register the bundle still see the correct English text via the
# macro's compile-time fallback (see architecture §12.13.3 for the
# deviation from the spec's auto-registration).
#
# Applications can also override individual keys via
# `I18nConfig::override_widget_strings(...)` — those overrides win over
# the framework bundle in the §12.13.5 lookup precedence. Use this to
# ship a Japanese translation of the a11y labels when teksilo-widgets
# itself only ships English and French.

# teksilo-charts: BarChart, LineChart, PieChart, ChartLegend. These keys
# are also in crates/teksilo-charts/locales/en-US.ftl, which must match.
chart-bar-summary =
    Bar chart, { $series ->
        [one] { $series } series
       *[other] { $series } series
    }, { $categories ->
        [one] { $categories } category
       *[other] { $categories } categories
    }
chart-line-summary =
    Line chart, { $series ->
        [one] { $series } series
       *[other] { $series } series
    }
chart-pie-summary =
    Pie chart, { $slices ->
        [one] { $slices } slice
       *[other] { $slices } slices
    }
chart-legend-name = Chart legend


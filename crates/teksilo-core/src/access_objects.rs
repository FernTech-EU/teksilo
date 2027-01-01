// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! The objects of a picture, for a screen reader and for the keyboard.
//!
//! A widget that paints a whole scene by itself (a timeline, a plan, a part
//! drawn with wgpu) is one node to a screen reader: what is in the picture is
//! not a widget, so nothing says it. [`AccessObjects`] is where the
//! application lists what the picture shows, each with a name, a place and what
//! can be done with it, and
//! [`access_objects`](crate::WidgetBuilder::access_objects) attaches the list to
//! the widget.
//!
//! ```ignore
//! let objects = AccessObjects::new(move |view| {
//!         clips.visible(view).map(|clip| {
//!             AccessObject::new(clip.key, Role::ListItem, clip.name)
//!                 .bounds(clip.rect)
//!                 .value(clip.duration)
//!                 .selected(clip.selected)
//!                 .action(Action::Click)
//!         }).collect()
//!     })
//!     .follow(&camera)
//!     .update_on(&clips_version)
//!     .on_action(move |key, _action, ctx| select_clip(key, ctx));
//!
//! let keys = objects.clone();
//! Timeline::new()
//!     .access_objects(&objects)
//!     .on_key(move |event, ctx| {
//!         if keys.handle_key(event, ctx) { Handled } else { Ignored }
//!     })
//! ```
//!
//! # When the list is read
//!
//! Handing objects to a screen reader walks the accessibility tree of the
//! whole window, so it is not done at each step of a camera. A signal given to
//! [`update_on`](AccessObjects::update_on) says that the objects changed: they
//! are published at the next frame. One given to
//! [`follow`](AccessObjects::follow) says that they only moved: they are
//! published once it has been still for 150 ms. A new size of the widget publishes
//! them too. A hidden widget publishes nothing, and does when it is shown.
//!
//! Publish what is visible, at most about a thousand objects: beyond, group them
//! ("Track 3, 140 clips") and give the parts of a group with
//! [`within`](AccessObject::within) once it is opened.
//!
//! # The keyboard
//!
//! One object can be [`current`](AccessObjects::current). While the widget has
//! focus, the screen reader is told that focus is on that object, and reads it.
//! The renderer has to show which one it is: nothing is drawn for it.
//! [`handle_key`](AccessObjects::handle_key) travels among the objects, and the
//! application calls it from its `on_key` when the arrows are for that: in a 3D
//! view, they may already turn the camera.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use accesskit::{Action, NodeId, Role};
use teksilo_canvas::{Rect, Size};

use crate::accessibility::text_runs::rect_union;
use crate::accessibility::{AccessNodeBuilder, SyntheticKind, synthetic_node_id};
use crate::event::{Key, Modifiers, WidgetEvent};
use crate::signal::{ObserverHandle, Signal};
use crate::widget::EventContext;
use crate::widget_id::WidgetId;

/// How long what is followed must be still before the objects are published.
const SETTLE: Duration = Duration::from_millis(150);

/// Past this many objects, a debug build says that they should be grouped.
const MANY: usize = 2000;

/// Whether a reader says the textual value of an object. AT-SPI has only a number
/// for a value, and AccessKit's adapter leaves the text out. VoiceOver is given
/// it for a list item or a tree item, and says nothing of it; an option has its
/// name in its place.
const VALUE_IS_READ: bool = cfg!(target_os = "windows");

/// One thing a picture shows, as a screen reader hears it.
///
/// See [`AccessObjects`].
#[derive(Debug, Clone)]
pub struct AccessObject {
    key: u64,
    role: Role,
    name: String,
    value: Option<String>,
    description: Option<String>,
    bounds: Option<Rect>,
    selected: Option<bool>,
    expanded: Option<bool>,
    disabled: bool,
    actions: Vec<Action>,
    within: Option<u64>,
}

impl AccessObject {
    /// An object the application knows as `key`, unique in its list and the
    /// same from one list to the next: a screen reader keeps its place by it.
    ///
    /// The objects of one parent should have one role: a screen reader then
    /// says which one this is ("3 of 12"), which it cannot for a mix.
    pub fn new(key: u64, role: Role, name: impl Into<String>) -> Self {
        Self {
            key,
            role,
            name: name.into(),
            value: None,
            description: None,
            bounds: None,
            selected: None,
            expanded: None,
            disabled: false,
            actions: Vec::new(),
            within: None,
        }
    }

    /// Where it is, in the widget's own space, in logical points.
    ///
    /// An object with no bounds is out of the view: it is listed, and the
    /// arrows do not stop on it. One that others are in is found around them.
    pub fn bounds(mut self, bounds: Rect) -> Self {
        self.bounds = Some(bounds);
        self
    }

    /// Its value: a duration, a length, a state.
    ///
    /// On Linux and macOS no screen reader would say it, so there it goes in front
    /// of the description.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// What is worth saying after its name and value.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Whether it is selected. Not called, it is not something one selects.
    ///
    /// Orca says it only of what is in a list of choices: list one, an object
    /// with `Role::ListBox`, and put the others [`within`](Self::within) it with
    /// `Role::ListBoxOption` (`Role::Tree` and `Role::TreeItem` do too).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Whether it is open. Not called, it is not something one opens.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Whether it refuses its actions for now.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Something that can be done with it, which
    /// [`on_action`](AccessObjects::on_action) then does. Call it once per
    /// action. Every object can be reached without asking for it.
    pub fn action(mut self, action: Action) -> Self {
        if !self.actions.contains(&action) {
            self.actions.push(action);
        }
        self
    }

    /// Put it inside the object `key` of the same list, wherever that one is
    /// in it. Its bounds stay in the widget's space.
    pub fn within(mut self, key: u64) -> Self {
        self.within = Some(key);
        self
    }

    /// Whether it is only the list others are in. One stops on what is in it:
    /// Orca takes focus on a list of choices for focus on the chosen one.
    fn is_a_list(&self) -> bool {
        matches!(self.role, Role::List | Role::ListBox | Role::Tree)
    }

    /// Its description, with its value in front where nothing else would say it.
    fn said_after_its_name(&self, value_is_read: bool) -> Option<String> {
        let value = self.value.as_deref().filter(|_| !value_is_read);
        match (value, self.description.as_deref()) {
            (Some(value), Some(description)) => Some(format!("{value}. {description}")),
            (one, other) => one.or(other).map(String::from),
        }
    }
}

type List = Box<dyn Fn(Size) -> Vec<AccessObject>>;
type OnAction = Box<dyn FnMut(u64, Action, &mut EventContext)>;

/// The objects of one widget's picture. `Clone` shares them, for the handlers of
/// that widget: another one has a list of its own.
///
/// See the [module documentation](self).
#[derive(Clone)]
pub struct AccessObjects {
    inner: Rc<Inner>,
}

struct Inner {
    list: List,
    on_action: RefCell<Option<OnAction>>,
    current: Signal<Option<u64>>,
    /// What this list listens to, `current` included.
    observers: RefCell<Vec<ObserverHandle>>,
    link: RefCell<Option<Link>>,
    /// The widget's size when they were last listed. A new size walks the tree.
    view: Cell<Size>,
    /// When what is followed last moved, until a frame sees it.
    moved_at: Cell<Option<Instant>>,
    /// When the objects are due, if they are waiting for it to settle.
    due_at: Cell<Option<Instant>>,
    /// The nodes of the last walk, for the requests that come back.
    nodes: RefCell<HashMap<NodeId, Published>>,
    /// Whether the widget has a context menu, which is then the one of each object.
    has_menu: Cell<bool>,
    /// Whether a walk listed the objects since the last [`AccessObjects::walked`].
    listed: Cell<bool>,
    /// Set while the tree itself changes `current`.
    settling: Cell<bool>,
    said_many: Cell<bool>,
}

/// An object a walk handed out.
#[derive(Clone, Copy)]
struct Published {
    key: u64,
    is_a_list: bool,
}

/// What an observer needs of the tree the widget is in.
struct Link {
    widget: WidgetId,
    shown: Signal<bool>,
    wake_at: Rc<Cell<Option<Instant>>>,
    accessibility_requested: Rc<Cell<bool>>,
    frame_requested: Rc<Cell<bool>>,
}

impl Inner {
    /// Publish at the next frame. A hidden widget is walked when it is shown.
    fn changed(&self) {
        if let Some(link) = &*self.link.borrow()
            && link.shown.get()
            && !self.settling.get()
        {
            link.accessibility_requested.set(true);
            link.frame_requested.set(true);
        }
    }

    /// Publish once it is still.
    fn moved(&self) {
        if let Some(link) = &*self.link.borrow()
            && link.shown.get()
        {
            let now = Instant::now();
            self.moved_at.set(Some(now));
            crate::wake::request_wake_at(&link.wake_at, now + SETTLE);
        }
    }
}

impl AccessObjects {
    /// The objects `list` returns for a view of the size it is given, in the
    /// order they are read. It runs each time they are published, and at each
    /// key [`handle_key`](Self::handle_key) takes.
    pub fn new(list: impl Fn(Size) -> Vec<AccessObject> + 'static) -> Self {
        let objects = Self {
            inner: Rc::new(Inner {
                list: Box::new(list),
                on_action: RefCell::new(None),
                current: Signal::new(None),
                observers: RefCell::default(),
                link: RefCell::new(None),
                view: Cell::new(Size::ZERO),
                moved_at: Cell::new(None),
                due_at: Cell::new(None),
                nodes: RefCell::default(),
                has_menu: Cell::new(false),
                listed: Cell::new(false),
                settling: Cell::new(false),
                said_many: Cell::new(false),
            }),
        };
        let current = objects.inner.current.clone();
        objects.update_on(&current)
    }

    /// Say that `signal` moves the objects without changing what they are: a
    /// camera, a scroll offset, a zoom. They are published once it has not
    /// changed for 150 ms.
    pub fn follow<T: Clone + 'static>(self, signal: &Signal<T>) -> Self {
        self.observe(signal, Inner::moved)
    }

    /// Say that `signal` changes what the objects are: the document, the
    /// selection. They are published at the next frame.
    pub fn update_on<T: Clone + 'static>(self, signal: &Signal<T>) -> Self {
        self.observe(signal, Inner::changed)
    }

    fn observe<T: Clone + 'static>(self, signal: &Signal<T>, then: fn(&Inner)) -> Self {
        let inner: Weak<Inner> = Rc::downgrade(&self.inner);
        let observer = signal.observe(move |_| {
            if let Some(inner) = inner.upgrade() {
                then(&inner);
            }
        });
        self.inner.observers.borrow_mut().push(observer);
        self
    }

    /// Do what the user asked of the object `key`: one of the actions it was
    /// given, and only while it is in the list and not disabled. A second call
    /// replaces the first.
    pub fn on_action(self, f: impl FnMut(u64, Action, &mut EventContext) + 'static) -> Self {
        *self.inner.on_action.borrow_mut() = Some(Box::new(f));
        self
    }

    /// The key of the object the keyboard and the screen reader are on.
    ///
    /// The application may set it, when the user clicks an object for example.
    /// It goes back to `None` when the object is no longer in the list, so an
    /// application that brings the current object into view keeps it in the
    /// list until it is there. Have the renderer follow it, to show it.
    pub fn current(&self) -> Signal<Option<u64>> {
        self.inner.current.clone()
    }

    /// Travel among the objects, or act on the current one. Returns whether the
    /// key was for that.
    ///
    /// - An arrow goes to the nearest object in that direction of the screen, in
    ///   any interface direction: first among those level with the current one,
    ///   then among the others. It stops on neither an object without bounds nor
    ///   one that holds others.
    /// - Page Up and Page Down go to the previous and the next of the list, which
    ///   reaches those two kinds too. Only a [`Role::List`], [`Role::ListBox`] or
    ///   [`Role::Tree`] is never stopped on: it is there for what is in it.
    /// - Home and End go to the first and the last of the list.
    /// - Enter and Space ask for [`Action::Click`] on the current object, and the
    ///   menu key for [`Action::ShowContextMenu`]. Neither is taken when the
    ///   object does not offer that action. Where the widget has a
    ///   [`context_menu`](crate::WidgetBuilder::context_menu), the menu key opens
    ///   it on the current object, without coming here.
    ///
    /// Call it from the widget's `on_key`.
    pub fn handle_key(&self, event: &WidgetEvent, ctx: &mut EventContext) -> bool {
        let WidgetEvent::KeyDown { key, modifiers, .. } = event else {
            return false;
        };
        if crate::widget_tree::is_context_menu_chord(*key, *modifiers) {
            return self.act_on_current(Action::ShowContextMenu, ctx);
        }
        if *modifiers != Modifiers::NONE {
            return false;
        }
        let towards = match key {
            Key::Enter | Key::Space => return self.act_on_current(Action::Click, ctx),
            Key::Home | Key::End | Key::PageUp | Key::PageDown => None,
            Key::ArrowLeft => Some(Towards::Left),
            Key::ArrowRight => Some(Towards::Right),
            Key::ArrowUp => Some(Towards::Up),
            Key::ArrowDown => Some(Towards::Down),
            _ => return false,
        };
        let objects = self.list();
        let next = match towards {
            Some(towards) => {
                let holders: HashSet<u64> = objects.iter().filter_map(|o| o.within).collect();
                let stops: Vec<(u64, Rect)> = objects
                    .iter()
                    .filter(|o| !holders.contains(&o.key))
                    .filter_map(|o| Some((o.key, o.bounds?)))
                    .collect();
                let from = self.inner.current.get().and_then(|key| {
                    let object = objects.iter().find(|o| o.key == key)?;
                    Some((key, object.bounds?))
                });
                match from {
                    Some(from) => nearest(from, &stops, towards).or(Some(from.0)),
                    None => stops.first().map(|(key, _)| *key),
                }
            }
            None => {
                let objects: Vec<_> = objects.iter().filter(|o| !o.is_a_list()).collect();
                let last = objects.len().saturating_sub(1);
                let here = objects
                    .iter()
                    .position(|o| Some(o.key) == self.inner.current.get());
                let i = match (key, here) {
                    (Key::End, _) => last,
                    (Key::PageUp, Some(here)) => here.saturating_sub(1),
                    (Key::PageDown, Some(here)) => last.min(here + 1),
                    _ => 0,
                };
                objects.get(i).map(|o| o.key)
            }
        };
        self.go_to(next);
        next.is_some()
    }

    fn go_to(&self, key: Option<u64>) {
        if key.is_some() && self.inner.current.get() != key {
            self.inner.current.set(key);
        }
    }

    fn list(&self) -> Vec<AccessObject> {
        (self.inner.list)(self.inner.view.get())
    }

    fn act_on_current(&self, action: Action, ctx: &mut EventContext) -> bool {
        self.inner
            .current
            .get()
            .is_some_and(|key| self.act(key, action, ctx))
    }

    fn act(&self, key: u64, action: Action, ctx: &mut EventContext) -> bool {
        // Asked of the objects as they are now: the user may be acting on one
        // that left since it was read.
        let offered = self
            .list()
            .iter()
            .any(|o| o.key == key && !o.disabled && o.actions.contains(&action));
        // Taken out while it runs, so that it may call back here.
        let Some(mut run) = offered
            .then(|| self.inner.on_action.borrow_mut().take())
            .flatten()
        else {
            return false;
        };
        run(key, action, ctx);
        self.inner.on_action.borrow_mut().get_or_insert(run);
        true
    }

    // ---------------------------------------------------------------
    // What the tree does with it
    // ---------------------------------------------------------------

    /// Take the widget's place in its tree. The last widget wins: a parent that
    /// is rebuilt attaches the same objects to its new child.
    pub(crate) fn attach(
        &self,
        widget: WidgetId,
        shown: Signal<bool>,
        wake_at: Rc<Cell<Option<Instant>>>,
        accessibility_requested: Rc<Cell<bool>>,
        frame_requested: Rc<Cell<bool>>,
    ) {
        *self.inner.link.borrow_mut() = Some(Link {
            widget,
            shown,
            wake_at,
            accessibility_requested,
            frame_requested,
        });
    }

    /// `widget` is gone: its tree has nothing more to hear, unless another widget
    /// took the objects since.
    pub(crate) fn detach(&self, widget: WidgetId) {
        self.inner
            .link
            .borrow_mut()
            .take_if(|link| link.widget == widget);
    }

    /// Called at each frame, before the walk: whether the objects are due.
    ///
    /// `now` is the tree's clock, which `simulated` says is not the real one, and
    /// `size` the widget's.
    pub(crate) fn due(&self, now: Instant, simulated: bool, shown: bool, size: Size) -> bool {
        let inner = &*self.inner;
        // Here and not in `emit`: the keys need it where no reader sees the widget.
        inner.view.set(size);
        if !shown {
            inner.moved_at.set(None);
            inner.due_at.set(None);
            return false;
        }
        if let Some(at) = inner.moved_at.take() {
            inner
                .due_at
                .set(Some(if simulated { now } else { at } + SETTLE));
        }
        match inner.due_at.get() {
            // The second half is a clock that was moved back.
            Some(at) if at <= now || at > now + SETTLE => true,
            Some(at) => {
                // The window has one wake, and it may just have been spent.
                if !simulated && let Some(link) = &*inner.link.borrow() {
                    crate::wake::request_wake_at(&link.wake_at, at);
                }
                false
            }
            None => false,
        }
    }

    /// The tree was walked, for whatever reason: the objects are published.
    pub(crate) fn walked(&self) {
        let inner = &*self.inner;
        // Also when the walk left the widget out, under a parent that hides or
        // merges what is in it: it would be due, and the window walked, forever.
        inner.moved_at.set(None);
        inner.due_at.set(None);
        if !inner.listed.replace(false) {
            return;
        }
        if let Some(key) = inner.current.get()
            && !inner.nodes.borrow().values().any(|o| o.key == key)
        {
            inner.settling.set(true);
            inner.current.set(None);
            inner.settling.set(false);
        }
    }

    /// Put the objects under the node of the widget `builder` is for, which has
    /// said by now whether it takes focus and has a context menu.
    pub(crate) fn emit(&self, builder: &mut AccessNodeBuilder, size: Size) {
        let Some(owner) = builder.owner_id() else {
            return;
        };
        // An image, or a node of no kind, is not something one goes into.
        if matches!(
            builder.role(),
            Role::Image | Role::Unknown | Role::GenericContainer
        ) {
            builder.set_role(Role::Group);
        }
        if builder.emits_no_children() {
            return;
        }
        let takes_focus = builder.actions().contains(&Action::Focus);
        let has_menu = builder.actions().contains(&Action::ShowContextMenu);
        self.inner.has_menu.set(has_menu);
        let mut objects = (self.inner.list)(size);
        self.check(&mut objects);
        let ids: Vec<NodeId> = objects
            .iter()
            .map(|o| synthetic_node_id(owner, o.key, SyntheticKind::PictureObject))
            .collect();
        let (roots, inside) = arrange(&objects);

        if let Some(key) = self.inner.current.get()
            && let Some(i) = objects.iter().position(|o| o.key == key)
        {
            builder.set_active_descendant(ids[i]);
        }
        let mut position = vec![None; objects.len()];
        for siblings in std::iter::once(&roots).chain(&inside) {
            if of_one_role(&objects, siblings) {
                for (n, &i) in siblings.iter().enumerate() {
                    position[i] = Some(n + 1);
                }
            }
        }
        if of_one_role(&objects, &roots) {
            builder.set_size_of_set(roots.len());
        }
        for &i in &roots {
            builder.inner_mut().push_child(ids[i]);
        }
        for (i, object) in objects.iter().enumerate() {
            let mut node = AccessNodeBuilder::for_widget(owner);
            node.set_role(object.role);
            node.set_name(object.name.as_str());
            if let Some(value) = &object.value {
                node.set_value(value.as_str());
            }
            if let Some(description) = object.said_after_its_name(VALUE_IS_READ) {
                node.set_description(description);
            }
            if let Some(selected) = object.selected {
                node.set_selected(selected);
            }
            if let Some(expanded) = object.expanded {
                node.set_expanded(expanded);
            }
            if let Some(position) = position[i] {
                node.set_position_in_set(position);
            }
            if takes_focus && !object.is_a_list() {
                node.add_action(Action::Focus);
            }
            if object.disabled {
                node.set_disabled();
            } else {
                for action in &object.actions {
                    node.add_action(*action);
                }
                if has_menu
                    && !object.is_a_list()
                    && !object.actions.contains(&Action::ShowContextMenu)
                {
                    node.add_action(Action::ShowContextMenu);
                }
            }
            if of_one_role(&objects, &inside[i]) {
                node.set_size_of_set(inside[i].len());
            }
            for &child in &inside[i] {
                node.inner_mut().push_child(ids[child]);
            }
            let (_, node, _, _) = node.build(owner);
            builder.push_picture_object(ids[i], node, around(&objects, &inside, i));
        }

        let mut nodes = self.inner.nodes.borrow_mut();
        nodes.clear();
        nodes.extend(ids.into_iter().zip(objects.iter().map(|o| Published {
            key: o.key,
            is_a_list: o.is_a_list(),
        })));
        self.inner.listed.set(true);
    }

    /// Drop the objects whose key another one has, and say what is wrong with
    /// the list in a debug build.
    fn check(&self, objects: &mut Vec<AccessObject>) {
        let mut keys = HashSet::with_capacity(objects.len());
        objects.retain(|o| {
            let first = keys.insert(o.key);
            debug_assert!(first, "two AccessObjects have the key {}", o.key);
            first
        });
        if cfg!(debug_assertions) && objects.len() > MANY && !self.inner.said_many.replace(true) {
            eprintln!(
                "teksilo: {} AccessObjects in one list. Each publication walks them all, and \
                 nobody listens to that many: list what is visible, and group it",
                objects.len()
            );
        }
    }

    /// What a screen reader asked of one of the nodes. Returns whether it was
    /// done.
    pub(crate) fn access_action(
        &self,
        widget: WidgetId,
        node: NodeId,
        action: Action,
        ctx: &mut EventContext,
    ) -> bool {
        let Some(Published { key, is_a_list }) = self.inner.nodes.borrow().get(&node).copied()
        else {
            return false;
        };
        if !is_a_list {
            self.go_to(Some(key));
        }
        if action == Action::Focus {
            ctx.request_focus(widget);
            return true;
        }
        if action == Action::ShowContextMenu && self.inner.has_menu.get() {
            // The tree opens the widget's menu, as it does for the menu key.
            return false;
        }
        self.act(key, action, ctx)
    }

    /// Where the current object is in the widget: the place for a menu about it.
    pub(crate) fn current_bounds(&self) -> Option<Rect> {
        let key = self.inner.current.get()?;
        self.list().into_iter().find(|o| o.key == key)?.bounds
    }
}

impl fmt::Debug for AccessObjects {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AccessObjects")
            .field("current", &self.inner.current.get())
            .field("published", &self.inner.nodes.borrow().len())
            .finish_non_exhaustive()
    }
}

/// The objects under the widget, and those under each object, by index and in
/// the order of the list. One whose parent is not in the list, or is inside it,
/// goes under the widget.
fn arrange(objects: &[AccessObject]) -> (Vec<usize>, Vec<Vec<usize>>) {
    let index: HashMap<u64, usize> = objects
        .iter()
        .enumerate()
        .map(|(i, o)| (o.key, i))
        .collect();
    let parent: Vec<Option<usize>> = objects
        .iter()
        .map(|o| o.within.and_then(|key| index.get(&key).copied()))
        .collect();
    // Whether climbing from an object reaches the widget.
    let mut reaches = vec![None; objects.len()];
    let mut roots = Vec::new();
    let mut inside = vec![Vec::new(); objects.len()];
    for (i, object) in objects.iter().enumerate() {
        let mut climbed = Vec::new();
        let mut at = Some(i);
        let ends = loop {
            let Some(here) = at else { break true };
            if let Some(known) = reaches[here] {
                break known;
            }
            // Until proven otherwise: meeting it again is a loop.
            reaches[here] = Some(false);
            climbed.push(here);
            at = parent[here];
        };
        for here in climbed {
            reaches[here] = Some(ends);
        }
        debug_assert!(
            ends && (object.within.is_none() || parent[i].is_some()),
            "the AccessObject {} is within {:?}, which is not in the list or is inside it",
            object.key,
            object.within
        );
        match parent[i].filter(|_| ends) {
            Some(parent) => inside[parent].push(i),
            None => roots.push(i),
        }
    }
    (roots, inside)
}

/// Where a reader finds an object: its bounds, or what surrounds the objects in
/// it. VoiceOver goes into nothing that has no size.
fn around(objects: &[AccessObject], inside: &[Vec<usize>], i: usize) -> Option<Rect> {
    objects[i].bounds.or_else(|| {
        inside[i]
            .iter()
            .filter_map(|&child| around(objects, inside, child))
            .reduce(rect_union)
    })
}

fn of_one_role(objects: &[AccessObject], siblings: &[usize]) -> bool {
    siblings.first().is_some_and(|&first| {
        siblings
            .iter()
            .all(|&i| objects[i].role == objects[first].role)
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Towards {
    Left,
    Right,
    Up,
    Down,
}

/// Two middles this near, in points, are on one line: a camera gives the objects
/// of a row places that differ by what an `f32` rounds.
const SAME: f32 = 0.01;

/// How an object lies from the current one, in one direction.
struct Step {
    /// Level with it: one would meet it by going straight.
    level: bool,
    /// Further aside than ahead: gone to only when nothing else is there.
    aside: bool,
    /// From the current one's far edge to its near edge, and to its far edge.
    near: f32,
    far: f32,
    /// Between the centres, along the direction and across it.
    along: f32,
    across: f32,
}

impl Step {
    /// `None` when `to` is not in that direction. `later` is whether it comes
    /// after the current one in the list, which orders two objects at one place.
    fn new(from: Rect, to: Rect, towards: Towards, later: bool) -> Option<Self> {
        let forward = matches!(towards, Towards::Right | Towards::Down);
        let (a, b) = match towards {
            Towards::Left | Towards::Right => (from, to),
            Towards::Up | Towards::Down => (turned(from), turned(to)),
        };
        let sign = if forward { 1.0 } else { -1.0 };
        let middle = |r: Rect| (r.x + r.width / 2.0, r.y + r.height / 2.0);
        let (from, to) = (middle(a), middle(b));
        let along = sign * (to.0 - from.0);
        let across = (to.1 - from.1).abs();
        let level = a.y < b.y + b.height && b.y < a.y + a.height;
        let here = along.abs() <= SAME && across <= SAME;
        let ahead = along > SAME || (here && later == forward);
        if !ahead {
            return None;
        }
        let (near, far) = if forward {
            (b.x - a.x - a.width, b.x + b.width - a.x - a.width)
        } else {
            (a.x - b.x - b.width, a.x - b.x)
        };
        Some(Self {
            level,
            aside: !level && across > along,
            near: near.max(0.0),
            far: far.max(0.0),
            along,
            across,
        })
    }

    /// Android's `FocusFinder` rule: straight ahead first, except that going up
    /// or down stops on a line that lies wholly before it.
    fn better_than(&self, other: &Self, towards: Towards) -> bool {
        if self.aside != other.aside {
            return other.aside;
        }
        if self.level != other.level {
            let (level, aside) = if self.level {
                (self, other)
            } else {
                (other, self)
            };
            let vertical = matches!(towards, Towards::Up | Towards::Down);
            return self.level != (vertical && aside.far <= level.near);
        }
        let weight = |s: &Self| 13.0 * s.near * s.near + s.across * s.across;
        (weight(self), self.along) < (weight(other), other.along)
    }
}

fn turned(r: Rect) -> Rect {
    Rect::new(r.y, r.x, r.height, r.width)
}

/// The key of the object nearest to `from` in that direction.
fn nearest(from: (u64, Rect), stops: &[(u64, Rect)], towards: Towards) -> Option<u64> {
    let at = stops.iter().position(|(key, _)| *key == from.0);
    let mut best: Option<(u64, Step)> = None;
    for (i, &(key, rect)) in stops.iter().enumerate() {
        if key == from.0 {
            continue;
        }
        if let Some(step) = Step::new(from.1, rect, towards, at.is_none_or(|at| i > at))
            && best
                .as_ref()
                .is_none_or(|(_, best)| step.better_than(best, towards))
        {
            best = Some((key, step));
        }
    }
    best.map(|(key, _)| key)
}

#[cfg(test)]
mod tests;

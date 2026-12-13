use crate::assets::{embedded_tray_icon_argb32, CoatInfo};
use purru_platform::WakeupSignal;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use zbus::blocking::connection;
use zbus::interface;
use zbus::object_server::SignalEmitter;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

#[derive(Debug, Clone)]
pub enum TrayCommand {
    ToggleSleep,
    SetScale(f32),
    SwitchPet(String),
    Quit,
}

#[derive(Clone)]
struct SharedTrayState {
    is_sleeping: Arc<AtomicBool>,
    dirty: Arc<AtomicBool>,
    revision: Arc<AtomicU32>,
    current_scale: Arc<Mutex<f32>>,
    current_pet: Arc<Mutex<String>>,
    coats: Arc<Vec<CoatInfo>>,
    tx: mpsc::Sender<TrayCommand>,
    wakeup: WakeupSignal,
}

impl SharedTrayState {
    fn bump_revision(&self) -> u32 {
        self.dirty.store(true, Ordering::Relaxed);
        self.revision.fetch_add(1, Ordering::SeqCst) + 1
    }

    fn send_cmd(&self, cmd: TrayCommand) {
        let _ = self.tx.send(cmd);
        self.wakeup.notify();
    }
}

struct StatusNotifierItem {
    icon: Option<(i32, i32, Vec<u8>)>,
    state: SharedTrayState,
}

#[interface(name = "org.kde.StatusNotifierItem")]
impl StatusNotifierItem {
    #[zbus(property)]
    fn category(&self) -> &str {
        "ApplicationStatus"
    }

    #[zbus(property)]
    fn id(&self) -> &str {
        "purru"
    }

    #[zbus(property)]
    fn title(&self) -> &str {
        "Purru Desktop Pet"
    }

    #[zbus(property)]
    fn status(&self) -> &str {
        "Active"
    }

    #[zbus(property)]
    fn icon_name(&self) -> &str {
        "purru"
    }

    #[zbus(property)]
    fn icon_pixmap(&self) -> Vec<(i32, i32, Vec<u8>)> {
        self.icon.iter().cloned().collect()
    }

    #[zbus(property)]
    fn item_is_menu(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn menu(&self) -> OwnedObjectPath {
        OwnedObjectPath::try_from("/MenuBar").expect("valid static dbus path")
    }

    fn activate(&self, _x: i32, _y: i32) {
        self.state.send_cmd(TrayCommand::ToggleSleep);
    }

    fn secondary_activate(&self, _x: i32, _y: i32) {
        self.state.send_cmd(TrayCommand::ToggleSleep);
    }

    fn context_menu(&self, _x: i32, _y: i32) {}
    fn scroll(&self, _delta: i32, _orientation: &str) {}
}

struct DBusMenu {
    state: SharedTrayState,
}

pub const ID_ROOT: i32 = 0;
pub const ID_SLEEP: i32 = 1;
pub const ID_SCALE_MENU: i32 = 2;
pub const ID_COAT_MENU: i32 = 3;
pub const ID_QUIT: i32 = 4;
pub const ID_SCALE_BASE: i32 = 10;
pub const ID_COAT_BASE: i32 = 100;

const SCALES: &[(f32, &str)] = &[
    (0.75, "Small (0.75x)"),
    (1.0, "Default (1.0x)"),
    (1.25, "Large (1.25x)"),
    (1.5, "XL (1.5x)"),
];

pub type MenuItemTuple = (i32, HashMap<String, OwnedValue>, Vec<OwnedValue>);

fn prop_str(s: &str) -> OwnedValue {
    Value::from(s).try_into().expect("str to OwnedValue")
}

fn prop_bool(b: bool) -> OwnedValue {
    Value::from(b).try_into().expect("bool to OwnedValue")
}

fn prop_i32(v: i32) -> OwnedValue {
    Value::from(v).try_into().expect("i32 to OwnedValue")
}

fn item_value(tuple: MenuItemTuple) -> OwnedValue {
    Value::from(tuple).try_into().expect("menu tuple to OwnedValue")
}

struct MenuNode {
    id: i32,
    props: HashMap<String, OwnedValue>,
    children: Vec<MenuNode>,
}

fn filter_props(
    mut props: HashMap<String, OwnedValue>,
    requested: &[String],
) -> HashMap<String, OwnedValue> {
    if requested.is_empty() {
        return props;
    }
    props.retain(|k, _| requested.iter().any(|r| r == k));
    props
}

fn serialize_node(node: MenuNode, depth: i32, requested_props: &[String]) -> MenuItemTuple {
    let props = filter_props(node.props, requested_props);
    let children = if depth == 0 {
        Vec::new()
    } else {
        let next_depth = if depth < 0 { -1 } else { depth - 1 };
        node.children
            .into_iter()
            .map(|c| item_value(serialize_node(c, next_depth, requested_props)))
            .collect()
    };
    (node.id, props, children)
}

fn find_node(node: MenuNode, target_id: i32) -> Option<MenuNode> {
    if node.id == target_id {
        return Some(node);
    }
    for child in node.children {
        if let Some(found) = find_node(child, target_id) {
            return Some(found);
        }
    }
    None
}

fn collect_group_props(
    node: MenuNode,
    ids: &[i32],
    requested_props: &[String],
    out: &mut Vec<(i32, HashMap<String, OwnedValue>)>,
) {
    if ids.is_empty() || ids.contains(&node.id) {
        out.push((node.id, filter_props(node.props, requested_props)));
    }
    for child in node.children {
        collect_group_props(child, ids, requested_props, out);
    }
}

fn build_menu_tree(
    sleeping: bool,
    cur_scale: f32,
    cur_pet: &str,
    coats: &[CoatInfo],
) -> MenuNode {
    let sleep_label = if sleeping { "Wake Up" } else { "Nap (Sleep)" };
    let sleep_node = MenuNode {
        id: ID_SLEEP,
        props: HashMap::from([
            ("label".into(), prop_str(sleep_label)),
            ("enabled".into(), prop_bool(true)),
            ("visible".into(), prop_bool(true)),
        ]),
        children: Vec::new(),
    };

    let scale_children = SCALES
        .iter()
        .enumerate()
        .map(|(idx, &(val, label))| {
            let checked = if (cur_scale - val).abs() < 0.05 { 1 } else { 0 };
            MenuNode {
                id: ID_SCALE_BASE + idx as i32,
                props: HashMap::from([
                    ("label".into(), prop_str(label)),
                    ("enabled".into(), prop_bool(true)),
                    ("visible".into(), prop_bool(true)),
                    ("toggle-type".into(), prop_str("radio")),
                    ("toggle-state".into(), prop_i32(checked)),
                ]),
                children: Vec::new(),
            }
        })
        .collect();
    let scale_node = MenuNode {
        id: ID_SCALE_MENU,
        props: HashMap::from([
            ("label".into(), prop_str("Size")),
            ("enabled".into(), prop_bool(true)),
            ("visible".into(), prop_bool(true)),
            ("children-display".into(), prop_str("submenu")),
        ]),
        children: scale_children,
    };

    let coat_children: Vec<MenuNode> = coats
        .iter()
        .enumerate()
        .map(|(idx, coat)| {
            let checked = if coat.id == cur_pet { 1 } else { 0 };
            MenuNode {
                id: ID_COAT_BASE + idx as i32,
                props: HashMap::from([
                    ("label".into(), prop_str(&coat.display_name)),
                    ("enabled".into(), prop_bool(true)),
                    ("visible".into(), prop_bool(true)),
                    ("toggle-type".into(), prop_str("radio")),
                    ("toggle-state".into(), prop_i32(checked)),
                ]),
                children: Vec::new(),
            }
        })
        .collect();
    let coat_node = MenuNode {
        id: ID_COAT_MENU,
        props: HashMap::from([
            ("label".into(), prop_str("Coat")),
            ("enabled".into(), prop_bool(!coat_children.is_empty())),
            ("visible".into(), prop_bool(true)),
            ("children-display".into(), prop_str("submenu")),
        ]),
        children: coat_children,
    };

    let quit_node = MenuNode {
        id: ID_QUIT,
        props: HashMap::from([
            ("label".into(), prop_str("Quit Purru")),
            ("enabled".into(), prop_bool(true)),
            ("visible".into(), prop_bool(true)),
        ]),
        children: Vec::new(),
    };

    MenuNode {
        id: ID_ROOT,
        props: HashMap::from([("children-display".into(), prop_str("submenu"))]),
        children: vec![sleep_node, scale_node, coat_node, quit_node],
    }
}

pub fn layout_for_parent(
    parent_id: i32,
    recursion_depth: i32,
    property_names: &[String],
    sleeping: bool,
    cur_scale: f32,
    cur_pet: &str,
    coats: &[CoatInfo],
) -> MenuItemTuple {
    let tree = build_menu_tree(sleeping, cur_scale, cur_pet, coats);
    match find_node(tree, parent_id) {
        Some(node) => serialize_node(node, recursion_depth, property_names),
        None => (parent_id, HashMap::new(), Vec::new()),
    }
}

impl DBusMenu {
    fn full_tree(&self) -> MenuNode {
        let sleeping = self.state.is_sleeping.load(Ordering::Relaxed);
        let cur_scale = *self.state.current_scale.lock().unwrap();
        let cur_pet = self.state.current_pet.lock().unwrap().clone();
        build_menu_tree(sleeping, cur_scale, &cur_pet, &self.state.coats)
    }

    fn handle_event(&self, id: i32, event_id: &str) -> Option<i32> {
        if event_id != "clicked" {
            return None;
        }
        match id {
            ID_SLEEP => {
                self.state.send_cmd(TrayCommand::ToggleSleep);
                Some(ID_ROOT)
            }
            ID_QUIT => {
                self.state.send_cmd(TrayCommand::Quit);
                None
            }
            x if (ID_SCALE_BASE..ID_SCALE_BASE + SCALES.len() as i32).contains(&x) => {
                let scale = SCALES[(x - ID_SCALE_BASE) as usize].0;
                *self.state.current_scale.lock().unwrap() = scale;
                self.state.bump_revision();
                self.state.send_cmd(TrayCommand::SetScale(scale));
                Some(ID_SCALE_MENU)
            }
            x if (ID_COAT_BASE..ID_COAT_BASE + self.state.coats.len() as i32).contains(&x) => {
                let coat = self.state.coats[(x - ID_COAT_BASE) as usize].id.clone();
                *self.state.current_pet.lock().unwrap() = coat.clone();
                self.state.bump_revision();
                self.state.send_cmd(TrayCommand::SwitchPet(coat));
                Some(ID_COAT_MENU)
            }
            _ => None,
        }
    }
}

#[interface(name = "com.canonical.dbusmenu")]
impl DBusMenu {
    #[zbus(property)]
    fn version(&self) -> u32 {
        3
    }

    #[zbus(property)]
    fn text_direction(&self) -> &str {
        "ltr"
    }

    #[zbus(property)]
    fn status(&self) -> &str {
        "normal"
    }

    #[zbus(property)]
    fn icon_theme_path(&self) -> Vec<String> {
        Vec::new()
    }

    fn get_layout(
        &self,
        parent_id: i32,
        recursion_depth: i32,
        property_names: Vec<String>,
    ) -> (u32, MenuItemTuple) {
        let rev = self.state.revision.load(Ordering::SeqCst);
        let sleeping = self.state.is_sleeping.load(Ordering::Relaxed);
        let cur_scale = *self.state.current_scale.lock().unwrap();
        let cur_pet = self.state.current_pet.lock().unwrap().clone();
        let tuple = layout_for_parent(
            parent_id,
            recursion_depth,
            &property_names,
            sleeping,
            cur_scale,
            &cur_pet,
            &self.state.coats,
        );
        (rev, tuple)
    }

    fn get_group_properties(
        &self,
        ids: Vec<i32>,
        property_names: Vec<String>,
    ) -> Vec<(i32, HashMap<String, OwnedValue>)> {
        let mut out = Vec::new();
        collect_group_props(self.full_tree(), &ids, &property_names, &mut out);
        out
    }

    fn get_property(&self, id: i32, name: &str) -> zbus::fdo::Result<OwnedValue> {
        let node = find_node(self.full_tree(), id)
            .ok_or_else(|| zbus::fdo::Error::Failed(format!("unknown menu id {id}")))?;
        node.props
            .get(name)
            .cloned()
            .ok_or_else(|| zbus::fdo::Error::Failed(format!("unknown property {name}")))
    }

    fn about_to_show(&self, _id: i32) -> bool {
        self.state.dirty.swap(false, Ordering::Relaxed)
    }

    fn about_to_show_group(&self, ids: Vec<i32>) -> (Vec<i32>, Vec<i32>) {
        if self.state.dirty.swap(false, Ordering::Relaxed) {
            (ids, Vec::new())
        } else {
            (Vec::new(), Vec::new())
        }
    }

    async fn event(
        &self,
        id: i32,
        event_id: &str,
        _data: OwnedValue,
        _timestamp: u32,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) {
        if let Some(parent) = self.handle_event(id, event_id) {
            let rev = self.state.revision.load(Ordering::SeqCst);
            let _ = Self::layout_updated(&emitter, rev, parent).await;
        }
    }

    async fn event_group(
        &self,
        events: Vec<(i32, String, OwnedValue, u32)>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> Vec<i32> {
        for (id, event_id, _, _) in events {
            if let Some(parent) = self.handle_event(id, &event_id) {
                let rev = self.state.revision.load(Ordering::SeqCst);
                let _ = Self::layout_updated(&emitter, rev, parent).await;
            }
        }
        Vec::new()
    }

    #[zbus(signal)]
    async fn layout_updated(
        emitter: &SignalEmitter<'_>,
        revision: u32,
        parent: i32,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn items_properties_updated(
        emitter: &SignalEmitter<'_>,
        updated_props: Vec<(i32, HashMap<String, OwnedValue>)>,
        removed_props: Vec<(i32, Vec<String>)>,
    ) -> zbus::Result<()>;
}

pub struct TrayHandle {
    state: SharedTrayState,
    conn: zbus::blocking::Connection,
}

impl TrayHandle {
    pub fn set_sleeping(&self, sleeping: bool) {
        let prev = self.state.is_sleeping.swap(sleeping, Ordering::Relaxed);
        if prev == sleeping {
            return;
        }
        let rev = self.state.bump_revision();
        let sleep_label = if sleeping { "Wake Up" } else { "Nap (Sleep)" };
        let updated = vec![(
            ID_SLEEP,
            HashMap::from([("label".into(), prop_str(sleep_label))]),
        )];
        if let Ok(iface_ref) = self
            .conn
            .object_server()
            .interface::<_, DBusMenu>("/MenuBar")
        {
            let emitter = iface_ref.signal_emitter();
            let _ = zbus::block_on(DBusMenu::items_properties_updated(
                emitter,
                updated,
                Vec::new(),
            ));
            let _ = zbus::block_on(DBusMenu::layout_updated(emitter, rev, ID_ROOT));
        }
    }
}

pub fn spawn_tray(
    coats: Vec<CoatInfo>,
    initial_pet: String,
    initial_scale: f32,
    tx: mpsc::Sender<TrayCommand>,
    wakeup: WakeupSignal,
) -> Option<TrayHandle> {
    let shared = SharedTrayState {
        is_sleeping: Arc::new(AtomicBool::new(false)),
        dirty: Arc::new(AtomicBool::new(false)),
        revision: Arc::new(AtomicU32::new(1)),
        current_scale: Arc::new(Mutex::new(initial_scale)),
        current_pet: Arc::new(Mutex::new(initial_pet)),
        coats: Arc::new(coats),
        tx,
        wakeup,
    };

    let service_name = format!("org.kde.StatusNotifierItem-{}-1", std::process::id());
    let sni = StatusNotifierItem {
        icon: embedded_tray_icon_argb32(),
        state: shared.clone(),
    };
    let menu = DBusMenu {
        state: shared.clone(),
    };

    let conn = match connection::Builder::session()
        .and_then(|b| b.name(service_name.as_str()))
        .and_then(|b| b.serve_at("/StatusNotifierItem", sni))
        .and_then(|b| b.serve_at("/MenuBar", menu))
        .and_then(|b| b.build())
    {
        Ok(c) => c,
        Err(err) => {
            log::warn!("System tray unavailable ({err}); continuing without tray");
            return None;
        }
    };

    let reg_conn = conn.clone();
    std::thread::Builder::new()
        .name("purru-tray".into())
        .spawn(move || {
            let proxy = zbus::blocking::Proxy::new(
                &reg_conn,
                "org.kde.StatusNotifierWatcher",
                "/StatusNotifierWatcher",
                "org.kde.StatusNotifierWatcher",
            );
            if let Ok(p) = proxy {
                let _: Result<(), _> =
                    p.call("RegisterStatusNotifierItem", &(service_name.as_str(),));
            }
            loop {
                std::thread::sleep(std::time::Duration::from_secs(60));
            }
        })
        .ok()?;

    Some(TrayHandle {
        state: shared,
        conn,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_coats() -> Vec<CoatInfo> {
        vec![
            CoatInfo {
                id: "orange_tabby".into(),
                display_name: "Mochi (Orange Tabby)".into(),
                dir: None,
            },
            CoatInfo {
                id: "tuxedo".into(),
                display_name: "Oreo (Tuxedo)".into(),
                dir: None,
            },
        ]
    }

    #[test]
    fn get_layout_returns_requested_submenu_not_root() {
        let coats = sample_coats();

        let (root_id, _, root_children) =
            layout_for_parent(ID_ROOT, 1, &[], false, 1.0, "orange_tabby", &coats);
        assert_eq!(root_id, ID_ROOT);
        assert_eq!(root_children.len(), 4);

        let (scale_id, scale_props, scale_children) =
            layout_for_parent(ID_SCALE_MENU, 1, &[], false, 1.25, "orange_tabby", &coats);
        assert_eq!(scale_id, ID_SCALE_MENU);
        assert!(scale_props.contains_key("children-display"));
        assert_eq!(scale_children.len(), 4);

        let (coat_id, _, coat_children) =
            layout_for_parent(ID_COAT_MENU, 1, &[], false, 1.25, "orange_tabby", &coats);
        assert_eq!(coat_id, ID_COAT_MENU);
        assert_eq!(coat_children.len(), 2);
    }

    #[test]
    fn recursion_depth_zero_omits_children() {
        let coats = sample_coats();
        let (id, _, children) =
            layout_for_parent(ID_SCALE_MENU, 0, &[], false, 1.0, "orange_tabby", &coats);
        assert_eq!(id, ID_SCALE_MENU);
        assert!(children.is_empty());
    }
}

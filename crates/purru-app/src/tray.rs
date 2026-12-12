use crate::assets::{embedded_tray_icon_argb32, CoatInfo};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use zbus::blocking::connection;
use zbus::interface;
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
    paused_sleep: Arc<AtomicBool>,
    current_scale: Arc<Mutex<f32>>,
    current_pet: Arc<Mutex<String>>,
    coats: Arc<Vec<CoatInfo>>,
    tx: mpsc::Sender<TrayCommand>,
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
        let _ = self.state.tx.send(TrayCommand::ToggleSleep);
    }

    fn secondary_activate(&self, _x: i32, _y: i32) {
        let _ = self.state.tx.send(TrayCommand::ToggleSleep);
    }

    fn context_menu(&self, _x: i32, _y: i32) {}
    fn scroll(&self, _delta: i32, _orientation: &str) {}
}

struct DBusMenu {
    state: SharedTrayState,
    revision: u32,
}

const ID_ROOT: i32 = 0;
const ID_SLEEP: i32 = 1;
const ID_SCALE_MENU: i32 = 2;
const ID_COAT_MENU: i32 = 3;
const ID_QUIT: i32 = 4;
const ID_SCALE_BASE: i32 = 10;
const ID_COAT_BASE: i32 = 100;

const SCALES: &[(f32, &str)] = &[
    (0.75, "Small (0.75x)"),
    (1.0, "Default (1.0x)"),
    (1.25, "Large (1.25x)"),
    (1.5, "XL (1.5x)"),
];

type MenuItemTuple = (i32, HashMap<String, OwnedValue>, Vec<OwnedValue>);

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

impl DBusMenu {
    fn build_tree(&self) -> MenuItemTuple {
        let mut root_props = HashMap::new();
        root_props.insert("children-display".into(), prop_str("submenu"));

        let paused = self.state.paused_sleep.load(Ordering::Relaxed);
        let sleep_label = if paused { "Wake Up" } else { "Nap (Sleep)" };
        let sleep_item = item_value((
            ID_SLEEP,
            HashMap::from([
                ("label".into(), prop_str(sleep_label)),
                ("enabled".into(), prop_bool(true)),
            ]),
            Vec::new(),
        ));

        let cur_scale = *self.state.current_scale.lock().unwrap();
        let mut scale_children = Vec::new();
        for (idx, &(val, label)) in SCALES.iter().enumerate() {
            let checked = if (cur_scale - val).abs() < 0.05 { 1 } else { 0 };
            scale_children.push(item_value((
                ID_SCALE_BASE + idx as i32,
                HashMap::from([
                    ("label".into(), prop_str(label)),
                    ("toggle-type".into(), prop_str("radio")),
                    ("toggle-state".into(), prop_i32(checked)),
                ]),
                Vec::new(),
            )));
        }
        let scale_menu = item_value((
            ID_SCALE_MENU,
            HashMap::from([
                ("label".into(), prop_str("Size")),
                ("children-display".into(), prop_str("submenu")),
            ]),
            scale_children,
        ));

        let cur_pet = self.state.current_pet.lock().unwrap().clone();
        let mut coat_children = Vec::new();
        for (idx, coat) in self.state.coats.iter().enumerate() {
            let checked = if coat.id == cur_pet { 1 } else { 0 };
            coat_children.push(item_value((
                ID_COAT_BASE + idx as i32,
                HashMap::from([
                    ("label".into(), prop_str(&coat.display_name)),
                    ("toggle-type".into(), prop_str("radio")),
                    ("toggle-state".into(), prop_i32(checked)),
                ]),
                Vec::new(),
            )));
        }
        let coat_menu = item_value((
            ID_COAT_MENU,
            HashMap::from([
                ("label".into(), prop_str("Coat")),
                ("children-display".into(), prop_str("submenu")),
                ("enabled".into(), prop_bool(!coat_children.is_empty())),
            ]),
            coat_children,
        ));

        let quit_item = item_value((
            ID_QUIT,
            HashMap::from([("label".into(), prop_str("Quit Purru"))]),
            Vec::new(),
        ));

        (
            ID_ROOT,
            root_props,
            vec![sleep_item, scale_menu, coat_menu, quit_item],
        )
    }
}

#[interface(name = "com.canonical.dbusmenu")]
impl DBusMenu {
    #[zbus(property)]
    fn version(&self) -> u32 {
        3
    }

    #[zbus(property)]
    fn status(&self) -> &str {
        "normal"
    }

    fn get_layout(
        &self,
        _parent_id: i32,
        _recursion_depth: i32,
        _property_names: Vec<String>,
    ) -> (u32, MenuItemTuple) {
        (self.revision, self.build_tree())
    }

    fn about_to_show(&mut self, _id: i32) -> bool {
        self.revision = self.revision.wrapping_add(1);
        true
    }

    fn event(&mut self, id: i32, event_id: &str, _data: OwnedValue, _timestamp: u32) {
        if event_id != "clicked" {
            return;
        }
        match id {
            ID_SLEEP => {
                let _ = self.state.tx.send(TrayCommand::ToggleSleep);
            }
            ID_QUIT => {
                let _ = self.state.tx.send(TrayCommand::Quit);
            }
            x if (ID_SCALE_BASE..ID_SCALE_BASE + SCALES.len() as i32).contains(&x) => {
                let scale = SCALES[(x - ID_SCALE_BASE) as usize].0;
                *self.state.current_scale.lock().unwrap() = scale;
                let _ = self.state.tx.send(TrayCommand::SetScale(scale));
            }
            x if (ID_COAT_BASE..ID_COAT_BASE + self.state.coats.len() as i32).contains(&x) => {
                let coat = self.state.coats[(x - ID_COAT_BASE) as usize].id.clone();
                *self.state.current_pet.lock().unwrap() = coat.clone();
                let _ = self.state.tx.send(TrayCommand::SwitchPet(coat));
            }
            _ => {}
        }
    }
}

pub struct TrayHandle {
    paused_sleep: Arc<AtomicBool>,
}

impl TrayHandle {
    pub fn set_paused_sleep(&self, paused: bool) {
        self.paused_sleep.store(paused, Ordering::Relaxed);
    }
}

pub fn spawn_tray(
    coats: Vec<CoatInfo>,
    initial_pet: String,
    initial_scale: f32,
    tx: mpsc::Sender<TrayCommand>,
) -> Option<TrayHandle> {
    let paused_sleep = Arc::new(AtomicBool::new(false));
    let shared = SharedTrayState {
        paused_sleep: paused_sleep.clone(),
        current_scale: Arc::new(Mutex::new(initial_scale)),
        current_pet: Arc::new(Mutex::new(initial_pet)),
        coats: Arc::new(coats),
        tx,
    };

    let service_name = format!("org.kde.StatusNotifierItem-{}-1", std::process::id());
    let sni = StatusNotifierItem {
        icon: embedded_tray_icon_argb32(),
        state: shared.clone(),
    };
    let menu = DBusMenu {
        state: shared,
        revision: 1,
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

    std::thread::Builder::new()
        .name("purru-tray".into())
        .spawn(move || {
            let proxy = zbus::blocking::Proxy::new(
                &conn,
                "org.kde.StatusNotifierWatcher",
                "/StatusNotifierWatcher",
                "org.kde.StatusNotifierWatcher",
            );
            if let Ok(p) = proxy {
                let _: Result<(), _> =
                    p.call("RegisterStatusNotifierItem", &(service_name.as_str(),));
            }
            // Keep connection alive for incoming D-Bus tray events until process exit.
            loop {
                std::thread::sleep(std::time::Duration::from_secs(60));
            }
        })
        .ok()?;

    Some(TrayHandle { paused_sleep })
}


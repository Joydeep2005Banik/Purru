/// Commands sent from a platform tray or menu bar to the main loop.
#[derive(Debug, Clone)]
pub enum TrayCommand {
    ToggleSleep,
    SetScale(f32),
    SwitchPet(String),
    Quit,
}

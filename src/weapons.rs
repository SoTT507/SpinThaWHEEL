//! The 14 weapon types of Monster Hunter World and Iceborne.
//! (Iceborne added no new weapon types, so the list is the same for both.)

use eframe::egui::Color32;

pub struct Weapon {
    pub name: &'static str,
    /// Used on the wheel when the full name does not fit.
    pub short: &'static str,
    pub ranged: bool,
    pub color: Color32,
}

pub const WEAPON_COUNT: usize = 14;

const fn w(name: &'static str, short: &'static str, ranged: bool, r: u8, g: u8, b: u8) -> Weapon {
    Weapon {
        name,
        short,
        ranged,
        color: Color32::from_rgb(r, g, b),
    }
}

pub const WEAPONS: [Weapon; WEAPON_COUNT] = [
    w("Great Sword", "GS", false, 180, 40, 40),
    w("Long Sword", "LS", false, 200, 90, 20),
    w("Sword & Shield", "SnS", false, 175, 135, 15),
    w("Dual Blades", "DB", false, 115, 145, 25),
    w("Hammer", "Hammer", false, 40, 135, 50),
    w("Hunting Horn", "HH", false, 20, 135, 110),
    w("Lance", "Lance", false, 20, 120, 155),
    w("Gunlance", "GL", false, 30, 85, 170),
    w("Switch Axe", "SA", false, 55, 60, 170),
    w("Charge Blade", "CB", false, 100, 50, 170),
    w("Insect Glaive", "IG", false, 150, 40, 160),
    w("Light Bowgun", "LBG", true, 180, 40, 120),
    w("Heavy Bowgun", "HBG", true, 90, 95, 110),
    w("Bow", "Bow", true, 130, 90, 50),
];

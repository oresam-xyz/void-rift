/// Ship definitions with escalating passive buffs
#[derive(Debug, Clone)]
pub struct ShipDef {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub fire_rate_mult: f32,
    pub damage_mult: f32,
    pub speed_mult: f32,
    pub shield_bonus: f32,
    pub required_unlock: &'static str, // empty = always available
}

pub fn get_ships() -> Vec<ShipDef> {
    vec![
        ShipDef {
            id: "sparrow",
            name: "Sparrow",
            description: "Standard-issue patrol craft. Reliable, if unremarkable.",
            fire_rate_mult: 1.0,
            damage_mult: 1.0,
            speed_mult: 1.0,
            shield_bonus: 0.0,
            required_unlock: "", // starter ship
        },
        ShipDef {
            id: "falcon",
            name: "Falcon",
            description: "Refit interceptor with improved fire systems and reinforced hull.",
            fire_rate_mult: 1.10,
            damage_mult: 1.0,
            speed_mult: 1.05,
            shield_bonus: 15.0,
            required_unlock: "ship_falcon",
        },
        ShipDef {
            id: "raptor",
            name: "Raptor",
            description: "Heavy assault frame. Triple engines, armored plating, weapon pods.",
            fire_rate_mult: 1.0,
            damage_mult: 1.20,
            speed_mult: 1.25,
            shield_bonus: 30.0,
            required_unlock: "ship_raptor",
        },
        ShipDef {
            id: "void_wraith",
            name: "Void Wraith",
            description: "Rift-tech prototype. Phase-shifted hull bends space around it.",
            fire_rate_mult: 1.15,
            damage_mult: 1.15,
            speed_mult: 1.15,
            shield_bonus: 50.0,
            required_unlock: "ship_voidwraith",
        },
    ]
}

pub fn find_ship(id: &str) -> Option<ShipDef> {
    get_ships().into_iter().find(|s| s.id == id)
}

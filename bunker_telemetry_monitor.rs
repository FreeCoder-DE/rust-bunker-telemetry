struct BunkerSystems {
    oxygen_percent: f64,
    generator_fuel_days: u32,
    food_water_days: u32,
    air_filter_integrity: u8,
    emp_shield_active: bool,
}

enum AlertLevel {
    Nominal,
    Warning(String),
    Critical(String),
}

impl BunkerSystems {
    fn check_status(&self) -> AlertLevel {
        if !self.emp_shield_active {
            return AlertLevel::Critical("EMP-Schild deaktiviert! Faradayscher Käfig prüfen!".to_string());
        }
        if self.oxygen_percent < 19.5 {
            return AlertLevel::Critical(format!("Sauerstoff kritisch niedrig: {:.1}%!", self.oxygen_percent));
        }
        if self.air_filter_integrity < 30 {
            return AlertLevel::Warning(format!("NBC-Luftfilter bald wechseln ({}% Restleistung)", self.air_filter_integrity));
        }
        if self.food_water_days < 180 {
            return AlertLevel::Warning(format!("Vorräte unter 6 Monaten ({} Tage übrig)", self.food_water_days));
        }
        AlertLevel::Nominal
    }

    fn print_dashboard(&self) {
        println!("==================================================");
        println!("   HIGH-TECH BUNKER TELEMETRIE (RUST CORE v1.0)   ");
        println!("==================================================");
        println!("Sauerstoffgehalt    : {:.1} %", self.oxygen_percent);
        println!("Notfall-Generator   : {} Tage Treibstoff", self.generator_fuel_days);
        println!("Langzeit-Vorräte    : {} Tage (~{:.1} Jahre)", self.food_water_days, self.food_water_days as f64 / 365.0);
        println!("NBC-Luftfilter      : {} % Integrität", self.air_filter_integrity);
        println!("EMP-Abschirmung     : {}", if self.emp_shield_active { "AKTIV [GESICHERT]" } else { "INAKTIV [GEFAHR]" });
        println!("--------------------------------------------------");

        match self.check_status() {
            AlertLevel::Nominal => println!("SYSTEM-STATUS: ALLES GRÜN – 100% AUTARK."),
            AlertLevel::Warning(msg) => println!("SYSTEM-STATUS: [WARNUNG] {}", msg),
            AlertLevel::Critical(msg) => println!("SYSTEM-STATUS: [ALARM] {}", msg),
        }
        println!("==================================================\n");
    }
}

fn main() {
    // 1. Normalbetrieb deines Bunkers (2 Jahre Vorräte = 730 Tage)
    let mut my_bunker = BunkerSystems {
        oxygen_percent: 20.9,
        generator_fuel_days: 750,
        food_water_days: 730,
        air_filter_integrity: 98,
        emp_shield_active: true,
    };

    println!(">>> Prüfung 1: Normalbetrieb");
    my_bunker.print_dashboard();

    // 2. Simulation nach 1,5 Jahren im Bunker
    my_bunker.food_water_days = 150;
    my_bunker.air_filter_integrity = 25;

    println!(">>> Prüfung 2: Nach 580 Tagen Autarkie");
    my_bunker.print_dashboard();
}

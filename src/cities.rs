/// A curated list of Karnataka cities/towns with their coordinates, used to
/// let the user pick which city's forecast to generate instead of always
/// fetching Mysore. Add more entries here as needed -- lat/lon only need to
/// be roughly city-center accurate for Open-Meteo's daily forecast.
pub struct City {
    pub name: &'static str,
    pub latitude: f64,
    pub longitude: f64,
}

pub const KARNATAKA_CITIES: &[City] = &[
    City { name: "Mysore", latitude: 12.2958, longitude: 76.6394 },
    City { name: "Bengaluru", latitude: 12.9716, longitude: 77.5946 },
    City { name: "Mangaluru", latitude: 12.9141, longitude: 74.8560 },
    City { name: "Hubballi", latitude: 15.3647, longitude: 75.1240 },
    City { name: "Belagavi", latitude: 15.8497, longitude: 74.4977 },
    City { name: "Kalaburagi", latitude: 17.3297, longitude: 76.8343 },
    City { name: "Ballari", latitude: 15.1394, longitude: 76.9214 },
    City { name: "Davanagere", latitude: 14.4644, longitude: 75.9218 },
    City { name: "Shivamogga", latitude: 13.9299, longitude: 75.5681 },
    City { name: "Tumakuru", latitude: 13.3379, longitude: 77.1173 },
    City { name: "Udupi", latitude: 13.3409, longitude: 74.7421 },
    City { name: "Hassan", latitude: 13.0072, longitude: 76.0962 },
    City { name: "Chikkamagaluru", latitude: 13.3161, longitude: 75.7720 },
    City { name: "Bidar", latitude: 17.9104, longitude: 77.5199 },
    City { name: "Bagalkot", latitude: 16.1691, longitude: 75.6636 },
    City { name: "Vijayapura", latitude: 16.8302, longitude: 75.7100 },
    City { name: "Raichur", latitude: 16.2076, longitude: 77.3463 },
    City { name: "Kolar", latitude: 13.1362, longitude: 78.1298 },
    City { name: "Mandya", latitude: 12.5242, longitude: 76.8958 },
    City { name: "Chitradurga", latitude: 14.2296, longitude: 76.3985 },
];

/// Prints a numbered list of cities and reads the user's choice from stdin.
/// Falls back to the first city (Mysore) on blank/invalid input rather than
/// failing the whole run, since this is meant to be a convenience prompt.
pub fn prompt_city_selection() -> &'static City {
    println!("Select a city for the weather report:");
    for (i, city) in KARNATAKA_CITIES.iter().enumerate() {
        println!("  {}. {}", i + 1, city.name);
    }
    print!("Enter a number (default 1 - Mysore): ");
    use std::io::Write;
    let _ = std::io::stdout().flush();

    let mut input = String::new();
    if std::io::stdin().read_line(&mut input).is_ok() {
        if let Ok(choice) = input.trim().parse::<usize>() {
            if choice >= 1 && choice <= KARNATAKA_CITIES.len() {
                return &KARNATAKA_CITIES[choice - 1];
            }
        }
    }

    println!("Using default: {}", KARNATAKA_CITIES[0].name);
    &KARNATAKA_CITIES[0]
}

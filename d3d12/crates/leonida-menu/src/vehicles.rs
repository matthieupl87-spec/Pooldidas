//! Every vehicle model of the 1.0.2.1 build that the menu offers, grouped for the Spawn vehicle pages.
//!
//! Generated from the entity names table (`vehicles.tsv`, nativedb, CC BY 4.0): the model names whose
//! MurmurHash3 key the game uses. The grouping is by hand, from the names; trains and names that are not
//! vehicles are left out. Labels are the table's display names, or the model name where that is not one.

use crate::model::Id;

/// One kind of vehicle: a page with a model choice and a spawn action.
pub struct Category {
    /// The item that opens its page.
    pub page: Id,
    /// The page's title.
    pub label: &'static str,
    /// The model choice's item.
    pub choice: Id,
    /// The spawn action's item.
    pub spawn: Id,
    /// What the choice shows, in the order of `models`.
    pub names: &'static [&'static str],
    /// The game's model names (their `model_key` spawns them).
    pub models: &'static [&'static str],
}

/// A page of categories.
pub struct Group {
    /// The item that opens its page.
    pub page: Id,
    pub label: &'static str,
    pub help: &'static str,
    pub categories: &'static [Category],
}

pub const GROUPS: &[Group] = &[
    Group {
        page: "go.vehicles.cars",
        label: "Cars",
        help: "Road cars, by kind.",
        categories: &[
            Category {
                page: "go.vehicles.super",
                label: "Super cars",
                choice: "spawn.c.super",
                spawn: "spawn.v.super",
                names: &["Cypher", "Granforma Zorrusso", "'95 Grotti Cheetah", "Grotti Itali RSX", "'96 Pegassi Infernus", "Pegassi Tempesta", "Pegassi Vitello", "Piccia Furia", "Progen Emerus", "Taci Ragno", "Truffade Thrax"],
                models: &["cypher", "zorrusso", "cheetah2", "italirsx", "infernus2", "tempesta", "vitello", "furia", "emerus", "ragno", "thrax"],
            },
            Category {
                page: "go.vehicles.sports",
                label: "Sports cars",
                choice: "spawn.c.sports",
                spawn: "spawn.v.sports",
                names: &["'90 Annis Elegy", "Ascot Paragon", "Benefactor Schutzen", "Bravado Banshee", "Coil Raiden", "Dinka Sugoi", "Emperor Sultan", "Emperor Vectre", "Grotti Carbonizzare", "Invetero Coquette", "Invetero Coquette D10", "Obey 8F Drafter", "Ocelot Jugular", "'88 Pfister Comet", "Pfister Comet S2", "Pfister Growler", "Pfister Neon", "Streamer 216-C"],
                models: &["elegy", "paragon", "schutzen", "banshee", "raiden", "sugoi", "sultan", "vectre", "carbonizzare", "coquette", "coquette4", "drafter", "jugular", "cometretro", "comet7", "growler", "neon", "216cstreamer"],
            },
            Category {
                page: "go.vehicles.muscle",
                label: "Muscle cars",
                choice: "spawn.c.muscle",
                spawn: "spawn.v.muscle",
                names: &["'65 Albany Buccaneer", "'07 Bravado Buffalo", "'19 Bravado Buffalo", "'69 Bravado Gauntlet Custom", "'68 Classique Stallion", "'80 Declasse Impaler", "'95 Declasse Impaler SZ", "'64 Declasse Mamba GT", "Declasse Vigero ZX Convertible", "Gauntlet4", "'77 Imponte Phoenix", "'82 Imponte Ruiner", "'72 Schyster Deviant", "Vapid Dominator", "'65 Vapid Dominator", "Vapid Dominator ASP", "Vapid Dominator GT", "'70 Vapid Ganado", "'32 Vapid Hustler"],
                models: &["buccaneer", "buffalo", "buffalo6", "gauntlet5", "stallion", "impaler6", "impaler5", "mambagt", "vigero3", "gauntlet4", "phoenix", "ruiner", "deviant", "dominator", "dominatorclassic", "dominator7", "dominator9", "ganado", "hustler"],
            },
            Category {
                page: "go.vehicles.lowriders",
                label: "Lowriders and customs",
                choice: "spawn.c.lowriders",
                spawn: "spawn.v.lowriders",
                names: &["Animus", "'65 Dundreary Chino", "Glitterbomb APOC", "Reynolds Kit Car", "Sovereign107", "'32 Vapid Golfer", "Vapid Lowline", "Windsor2"],
                models: &["animus", "chino", "slamvan", "wymankitcar", "sovereign107", "golfcarthotrod", "lowline", "windsor2"],
            },
            Category {
                page: "go.vehicles.classics",
                label: "Classics",
                choice: "spawn.c.classics",
                spawn: "spawn.v.classics",
                names: &["'59 Albany Devanity", "'85 Albany Emperor", "'50 Albany Hermes", "'77 Albany Manana", "'55 Declasse Bobcat 500", "'71 Declasse Parkland", "'72 Declasse Tulip", "'78 Declasse Tulip M-100", "'74 Declasse Vamos", "'81 Declasse Walton", "'93 Dundreary Arcturus", "'64 Invetero Coquette", "'85 Karin Futo", "'85 Schyster Woodland", "'61 Sirius Sungrazer", "'67 Transgressor", "'55 Vapid Stanier", "'92 Willard Grouse", "'90 Willard Lasso", "'83 Willard Moocher", "'95 Willard Trotter", "'85 Übermacht Sentinel"],
                models: &["devanity", "emperor", "hermes", "manana", "declasse500", "parkland", "tulip", "tulip2", "vamos", "walton", "arcturus", "coquette2", "futo", "woodland", "sungrazer", "transgressor", "stanier55", "grouse", "lasso", "moocher", "trotter", "sentinelclassic2"],
            },
            Category {
                page: "go.vehicles.sedans",
                label: "Sedans and coupes",
                choice: "spawn.c.sedans",
                spawn: "spawn.v.sedans",
                names: &["Albany Primo", "Albany V-STR", "Benefactor Schafter S", "Benefactor Schafter V12", "Benefactor Spritz", "BF Greta", "Clarion", "Declasse Akane", "'20 Declasse Impaler", "Del Perro Erode", "Dinka Chavos XS", "Intruder", "Karin Asterope GZ", "'98 Karin Feroci", "Maibatsu Penumbra", "'97 Maibatsu Penumbra FF", "Obey Tailgater S", "Picador", "Schyster PMP 700", "'98 Vapid Stanier", "Vapid Stanier G2", "Willard"],
                models: &["primo", "vstr", "schafters", "schafter3", "spritz", "greta", "clarion", "akane", "meritlx", "erode", "chavosxs", "intruder", "asterope2", "feroci", "penumbra", "penumbraff", "tailgater2", "picador", "pmp700", "stanier", "stanierg2", "willard"],
            },
            Category {
                page: "go.vehicles.compacts",
                label: "Compacts",
                choice: "spawn.c.compacts",
                spawn: "spawn.v.compacts",
                names: &["'85 Dinka Blista", "Maibatsu Iota", "Nagasaki Nimbe", "Nepa", "Shift-E FAN-E"],
                models: &["blista2", "iota", "nimbe", "nepa", "eboost"],
            },
            Category {
                page: "go.vehicles.suvs",
                label: "SUVs",
                choice: "spawn.c.suvs",
                spawn: "spawn.v.suvs",
                names: &["Albany Cavalcade XL", "Ambergris Torlan", "Benefactor XLS", "Bravado Gresley XT", "Contender", "Declasse Granger", "Declasse Granger 3600LX", "Dundreary Landstalker XL", "Gallivanter Baller", "Gallivanter Baller ST-D", "Guardiantx2", "Karin Allander", "'92 Mammoth Patriot", "Pegassi Toros", "Pfister Astron", "Torlan", "Vapid Aleutian", "Vapid Montagne", "Vapid Montagne XL", "Übermacht APOC", "Übermacht Rebla GTS"],
                models: &["cavalcade3", "dubsta", "xls", "gresleyxt", "contender", "granger", "granger3600lx", "landstalker2", "baller2", "baller8", "guardiantx2", "allander", "patriot3", "toros", "astron", "torlan", "aleutian", "montagne", "montagnexl", "zion2", "reblagts"],
            },
            Category {
                page: "go.vehicles.offroad",
                label: "Off-road",
                choice: "spawn.c.offroad",
                spawn: "spawn.v.offroad",
                names: &["'95 Annis Hellion", "'77 BF Bandito", "'82 Canis Crawler", "Canis Kamacho", "Canis Mesa", "'86 Declasse Rancher", "Dinka Verus", "'67 Dominator Buggy", "Dorado", "HVY Wastelander", "'73 Injection", "'84 Karin Rebel", "Nagasaki Street Blazer", "Vapid Caracara 4x4", "Vapid Riata", "'70 Vapid Riata", "Vapid Sandking XL", "Vapid Sandking XT"],
                models: &["hellion", "bandito", "crawler", "kamacho", "mesa", "rancher", "verus", "dominatorbuggy", "dorado", "wastelander", "bfinjection4", "rebel", "blazer4", "caracara4x4", "riata", "riataclassic", "sandking_4dr", "sandkingxt"],
            },
            Category {
                page: "go.vehicles.pickups",
                label: "Pickups",
                choice: "spawn.c.pickups",
                spawn: "spawn.v.pickups",
                names: &["Bison4", "Bravado Aphid", "Bravado Bison", "Bravado Bison 1800", "Bravado Bison 3800", "'95 Bravado Bison 900", "Bravado Bogan", "'84 Declasse Bobcat XL", "'67 Declasse Yosemite", "Hauners Ridgway", "Reclaimerclassic", "Vapid Montagne Pickup", "Vapid Reclaimer", "Vapid Shifter"],
                models: &["bison4", "aphid", "bison", "bison1800", "bison3800", "bison900", "bogan", "bobcatxl", "yosemite", "ridgway", "reclaimerclassic", "montagnepu", "reclaimer", "shifter"],
            },
            Category {
                page: "go.vehicles.vans",
                label: "Vans",
                choice: "spawn.c.vans",
                spawn: "spawn.v.vans",
                names: &["Bravado Sojourn", "'74 Bravado Youga", "'79 Bravado Youga XL", "Brute Boxville", "Brute Taco Van", "Burrito", "JoBuilt MB2-10", "Karin Vivanite", "'78 Osprey Journey", "Vapid Rumpo", "Vapid Speedo", "Voyager"],
                models: &["minivan", "youga2", "yougaxl", "boxville", "taco", "burrito", "mb210", "vivanite", "journey", "rumpo", "speedo", "voyager"],
            },
        ],
    },
    Group {
        page: "go.vehicles.two_wheels",
        label: "Two wheels",
        help: "Motorcycles and bicycles.",
        categories: &[
            Category {
                page: "go.vehicles.bikes",
                label: "Motorcycles",
                choice: "spawn.c.bikes",
                spawn: "spawn.v.bikes",
                names: &["Blade 500", "Carbonrs", "Dinka Double-T", "'72 Dinka Enduro", "LCC Avarus", "Maibatsu Manchez", "Maibatsu Sanchez", "Nagasaki SFB 1000", "Principe Esskey", "Principe Lectro", "Walter Lombike", "'72 Western Cliffhanger", "Western Nightblade", "Western Zombie Bobber", "Übermacht FCR 1000"],
                models: &["blade500", "carbonrs", "double", "enduro", "avarus", "manchez", "sanchez", "sfb1000", "esskey", "lectro", "lombike", "cliffhanger", "nightblade2", "zombieb", "fcr"],
            },
            Category {
                page: "go.vehicles.bicycles",
                label: "Bicycles",
                choice: "spawn.c.bicycles",
                spawn: "spawn.v.bicycles",
                names: &["Del Perro Scorcher", "Endurex Aerobike", "Pulsebike", "Tuff BMX", "Walter Cruiser", "Walter Crusher"],
                models: &["scorcher", "tribike", "pulsebike", "bmx", "cruiser", "crusher"],
            },
        ],
    },
    Group {
        page: "go.vehicles.work_and_services",
        label: "Work and services",
        help: "Emergency, army, trucks, buses, machines, trailers.",
        categories: &[
            Category {
                page: "go.vehicles.emergency",
                label: "Emergency and army",
                choice: "spawn.c.emergency",
                spawn: "spawn.v.emergency",
                names: &["Alvinov1", "Ambulance2", "Brute Police Riot", "Brute Ripley", "Declasse Ambulance", "Hauners APC", "Hauners Brigade", "Hauners Rhino Tank", "'99 Interstate Stockade", "Marshall", "MTL Pumper", "Yosemite1500"],
                models: &["alvinov1", "ambulance2", "riot", "ripley", "ambulance", "apc", "brigade", "rhino", "stockade", "marshall", "firetruk2", "yosemite1500"],
            },
            Category {
                page: "go.vehicles.trucks",
                label: "Trucks",
                choice: "spawn.c.trucks",
                spawn: "spawn.v.trucks",
                names: &["Benson", "Biff", "Burnished Alvino", "Cartright Hauler", "Dump", "Flatdeck", "'80 Interstate Yankee", "Maibatsu Mule", "MTL Packer", "Tiptruck"],
                models: &["benson", "biff", "phantom3", "hauler", "dump", "flatdeck", "towtruck", "mule", "packer", "tiptruck"],
            },
            Category {
                page: "go.vehicles.buses",
                label: "Buses",
                choice: "spawn.c.buses",
                spawn: "spawn.v.buses",
                names: &["Brute Rental Bus", "Bus2", "Coach", "Shuttle", "Whiffler Airport Bus"],
                models: &["rentalbus", "bus2", "coach", "shuttle", "airbus"],
            },
            Category {
                page: "go.vehicles.industrial",
                label: "Machines and farm",
                choice: "spawn.c.industrial",
                spawn: "spawn.v.industrial",
                names: &["Airmule", "B3000 Excavator", "Furrow TC 2350", "HVY Airtug", "HVY Bulldozer", "'99 Jack Sheepe Fieldmaster", "JoBuilt Rubble", "Lifta", "Metromule", "MTL CR5013", "Mucker", "Sprayer", "Spreader", "TH42 Telehandler"],
                models: &["airmule", "digger", "furrowtc2350", "airtug", "bulldozer", "tractor2", "rubble", "forklift", "metromule", "crane", "muckspreader", "sprayer", "spreader", "telehandler"],
            },
            Category {
                page: "go.vehicles.trailers",
                label: "Trailers",
                choice: "spawn.c.trailers",
                spawn: "spawn.v.trailers",
                names: &["Advert Trailer", "Baggage Trailer (trailerbaggage1)", "Baggage Trailer (trailerbaggage2)", "Bale Trailer", "Boat Trailer (trailerboats1)", "Boat Trailer (trailerboats2)", "Boat Trailer (trailerboats3)", "Boat Trailer (trailerboats4)", "Boat Trailer (trailerboats5)", "Gooseneck Trailer", "Grain Trailer", "Quad Trailer", "Trailer (trailerbox)", "Trailer (trailercar)", "Trailer (trailerfood)", "Trailer (trailerfuel)", "Trailer (trailergenerator)", "Trailer (trailerjetfuel)", "Trailer (trailerlivestock)", "Trailer (trailermotorbike)", "Trailer (trailersmall)", "Trailer (trailersmoker)", "Trailer (trailertip)", "Trailer (traileruld1)", "Trailer (traileruld2)", "Trailers", "Wyman Trailer"],
                models: &["traileradvert", "trailerbaggage1", "trailerbaggage2", "baletrailer", "trailerboats1", "trailerboats2", "trailerboats3", "trailerboats4", "trailerboats5", "trailergooseneck", "graintrailer", "quadtrailer", "trailerbox", "trailercar", "trailerfood", "trailerfuel", "trailergenerator", "trailerjetfuel", "trailerlivestock", "trailermotorbike", "trailersmall", "trailersmoker", "trailertip", "traileruld1", "traileruld2", "trailers", "trailerwyman"],
            },
        ],
    },
    Group {
        page: "go.vehicles.water",
        label: "Water",
        help: "Boats, jet skis and inflatables (best on water).",
        categories: &[
            Category {
                page: "go.vehicles.boats",
                label: "Boats",
                choice: "spawn.c.boats",
                spawn: "spawn.v.boats",
                names: &["Airgator Airboat 09", "Bombora S23 CCS", "Calder", "Calder Dibnah", "Calder Marquis", "Calder Shasa", "Calder Yakuruna", "Dingus Como", "Dingus Garda", "Fathom FR36", "Hulls Pontoon", "Hulls Seacab", "Jubilee", "L35P", "Lure Predator L20S", "Mer-Can Blast", "Mer-Can Outlaw", "Nagasaki Tao", "Rugger Cretacean", "Rugger Fortune", "Rugger Hemming", "Rugger Rhode", "Sea Enchantress", "Shitzu Squalo", "Speeder 700 GT", "Swamp"],
                models: &["airgator", "bombora", "calder", "dibnah", "marquis", "shasa", "yakuruna", "dinghy", "coastguard", "fr36", "pontoon", "seacab", "jubilee", "lurepredator", "skivvy", "blast", "outlaw", "tao", "cretacean", "fortune", "hemming", "rhode", "seaenchantress", "squalo", "speeder700gt", "swamp"],
            },
            Category {
                page: "go.vehicles.jetskis",
                label: "Jet skis and small craft",
                choice: "spawn.c.jetskis",
                spawn: "spawn.v.jetskis",
                names: &["Crest Kayak", "Hydroblast", "Inflatable Flamingo", "Inflatable Towring", "Seashark Azure", "Seashark Sedna"],
                models: &["kayak", "seashark", "inflatableflamingo", "inflatabletowring", "azure", "sedna"],
            },
        ],
    },
    Group {
        page: "go.vehicles.air",
        label: "Air",
        help: "Helicopters and planes (they appear on the ground).",
        categories: &[
            Category {
                page: "go.vehicles.helis",
                label: "Helicopters",
                choice: "spawn.c.helis",
                spawn: "spawn.v.helis",
                names: &["Bottcher Buzzard", "Buckingham Maverick", "Buckingham Swift", "Buckingham Valkyrie", "Buckingham Volatus", "Hauners Cargobob", "Nagasaki Sea Sparrow", "Polmav", "SuperVolito"],
                models: &["buzzard", "maverick", "swift", "valkyrie", "volatus", "cargobob", "seasparrow", "polmav", "supervolito"],
            },
            Category {
                page: "go.vehicles.planes",
                label: "Planes",
                choice: "spawn.c.planes",
                spawn: "spawn.v.planes",
                names: &["Bottcher 015A", "Bottcher 020", "Bottcher Duster", "Buckingham Shamal", "Decker Crake", "Hauners P-996 LAZER", "Lapwing 300-H", "Lapwing Mallard", "Lapwing Mammatus", "Mammoth Dodo", "Nimbus"],
                models: &["jet2", "jet", "duster", "shamal", "crake", "lazer", "duster2", "mallard", "mammatus", "dodo", "nimbus"],
            },
        ],
    },
    Group {
        page: "go.vehicles.other",
        label: "Other",
        help: "Small and odd vehicles.",
        categories: &[
            Category {
                page: "go.vehicles.misc",
                label: "Odd ones",
                choice: "spawn.c.misc",
                spawn: "spawn.v.misc",
                names: &["Boomazoom", "Maibatsu Caddy", "'82 Maibatsu Caddy", "Wheelchair"],
                models: &["mobilityscooter", "caddy", "caddy2", "wheelchair"],
            },
        ],
    },
];

/// How many categories there are in all.
pub const CATEGORIES: usize = {
    let mut n = 0;
    let mut i = 0;
    while i < GROUPS.len() {
        n += GROUPS[i].categories.len();
        i += 1;
    }
    n
};

/// The categories in order, each with its place among all of them.
pub fn categories() -> impl Iterator<Item = (usize, &'static Category)> {
    GROUPS.iter().flat_map(|g| g.categories.iter()).enumerate()
}

/// The category whose choice or spawn item `id` is, with its place among all of them.
pub fn category(id: &str) -> Option<(usize, &'static Category)> {
    categories().find(|(_, c)| c.choice == id || c.spawn == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_category_has_as_many_names_as_models_and_a_model_once() {
        let mut all: Vec<&str> = Vec::new();
        for (_, c) in categories() {
            assert_eq!(c.names.len(), c.models.len(), "{}", c.label);
            assert!(!c.models.is_empty(), "{}", c.label);
            all.extend(c.models);
        }
        let n = all.len();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), n);
        assert_eq!(n, 315);
        assert_eq!(categories().count(), CATEGORIES);
    }
}

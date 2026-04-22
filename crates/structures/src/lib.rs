use gol_core::Pattern;

/// Patterns prédéfinis : glider classique et ses variantes

pub fn glider() -> Pattern {
    // Glider Conway classique (5 cellules)
    Pattern::new(vec![
        (1, 0),
        (2, 1),
        (0, 2), (1, 2), (2, 2),
    ]).with_name("glider")
}

pub fn lwss() -> Pattern {
    // Lightweight spaceship (LWSS)
    Pattern::new(vec![
        (1,0),(4,0),
        (0,1),
        (0,2),(4,2),
        (0,3),(1,3),(2,3),(3,3),
    ]).with_name("lwss")
}

pub fn mwss() -> Pattern {
    // Middleweight spaceship (MWSS)
    Pattern::new(vec![
        (2,0),
        (0,1),(4,1),
        (5,2),
        (0,3),(5,3),
        (1,4),(2,4),(3,4),(4,4),(5,4),
    ]).with_name("mwss")
}

pub fn blinker() -> Pattern {
    Pattern::new(vec![(0,1),(1,1),(2,1)]).with_name("blinker")
}

pub fn toad() -> Pattern {
    Pattern::new(vec![
        (1,0),(2,0),(3,0),
        (0,1),(1,1),(2,1),
    ]).with_name("toad")
}

pub fn beacon() -> Pattern {
    Pattern::new(vec![
        (0,0),(1,0),
        (0,1),
        (3,2),(3,3),
        (2,3),(3,3),
    ]).with_name("beacon")
}

pub fn block() -> Pattern {
    Pattern::new(vec![(0,0),(1,0),(0,1),(1,1)]).with_name("block")
}

pub fn beehive() -> Pattern {
    Pattern::new(vec![
        (1,0),(2,0),
        (0,1),(3,1),
        (1,2),(2,2),
    ]).with_name("beehive")
}

pub fn r_pentomino() -> Pattern {
    // R-pentomino célèbre pour sa longue durée de vie
    Pattern::new(vec![
        (1,0),(2,0),
        (0,1),(1,1),
        (1,2),
    ]).with_name("r_pentomino")
}

pub fn gosper_gun() -> Pattern {
    // Gosper glider gun
    let rle = "24bo$22bobo$12b2o6b2o12b2o$11bo3bo4b2o12b2o$2o8bo5bo3b2o$2o8bo3bobo4bobo$18bo4bobo$19b5obo$20bo3bo$21b3o$22bo!";
    Pattern::from_rle(rle).unwrap_or_else(|_| Pattern::new(vec![])).with_name("gosper_gun")
}

/// Retourne tous les patterns disponibles par nom
pub fn all_patterns() -> Vec<(&'static str, Pattern)> {
    vec![
        ("glider",      glider()),
        ("lwss",        lwss()),
        ("mwss",        mwss()),
        ("blinker",     blinker()),
        ("toad",        toad()),
        ("beacon",      beacon()),
        ("block",       block()),
        ("beehive",     beehive()),
        ("r_pentomino", r_pentomino()),
        ("gosper_gun",  gosper_gun()),
    ]
}

/// Lookup par nom
pub fn by_name(name: &str) -> Option<Pattern> {
    all_patterns().into_iter().find_map(|(n, p)| if n == name { Some(p) } else { None })
}

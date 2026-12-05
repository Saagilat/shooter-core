//! Sight config: zoom, FOV, ADS timing and weapon compatibility.
use sim_core::config::{read_json, SightTable, WeaponTable};
use sim_core::lean::advance_ads;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("sim-core is inside the workspace")
        .to_path_buf()
}

fn sights() -> SightTable {
    read_json(&root().join("server/core/configs/sights.json")).expect("sights load")
}

#[test]
fn sights_get_narrower_and_slower_with_zoom() {
    let table = sights();
    for name in ["iron", "1x", "2x"] {
        assert!(table.contains_key(name), "missing sight {name}");
    }
    assert!(table["2x"].fov_scale < table["1x"].fov_scale);
    assert!(table["1x"].fov_scale < table["iron"].fov_scale);
    assert!(table["2x"].ads_time_s > table["1x"].ads_time_s);
    assert!(table["1x"].ads_time_s > table["iron"].ads_time_s);
    assert!(table["2x"].zoom() > table["1x"].zoom());
    assert!(table["1x"].zoom() > table["iron"].zoom());
}

#[test]
fn weapons_list_only_compatible_sights() {
    let weapons: WeaponTable =
        read_json(&root().join("server/core/configs/weapons.json")).expect("weapons load");
    for weapon in ["ar", "smg"] {
        let names = &weapons[weapon].sights;
        for sight in ["iron", "1x", "2x"] {
            assert!(
                names.iter().any(|name| name == sight),
                "{weapon} lacks {sight}"
            );
        }
    }
    let pistol = &weapons["pistol"].sights;
    assert!(pistol.iter().any(|name| name == "iron"));
    assert!(pistol.iter().any(|name| name == "1x"));
    assert!(!pistol.iter().any(|name| name == "2x"));
}

#[test]
fn sight_ads_time_controls_the_raise_speed() {
    let table = sights();
    let mut game =
        sim_bootstrap::load_match(&root(), "content/scenarios/basic3v3.json").expect("match loads");
    game.agents[0].ads = true;
    game.agents[0].ads_amount = 0.0;
    let step = 1.0 / 128.0;
    for _ in 0..24 {
        advance_ads(&mut game.agents[0], step, table["iron"].ads_time_s);
    }
    assert!(
        game.agents[0].ads_amount >= 1.0,
        "iron should be fully raised after 0.2 s"
    );

    game.agents[0].ads_amount = 0.0;
    for _ in 0..24 {
        advance_ads(&mut game.agents[0], step, table["2x"].ads_time_s);
    }
    assert!(
        game.agents[0].ads_amount < 1.0,
        "2x should still be raising after 0.2 s"
    );
}

#[test]
fn zoom_and_narrow_fov_reach_the_observation() {
    let mut game =
        sim_bootstrap::load_match(&root(), "content/scenarios/basic3v3.json").expect("match loads");
    let table = sights();
    let sight = &table[game.sight_name()];
    let observation = game.observe(0);
    assert!((observation.me.zoom - sight.zoom()).abs() < 1e-9);
    let hip = game.effective_fov(0);
    game.agents[0].ads_amount = 1.0;
    let ads = game.effective_fov(0);
    assert!((hip - 100.0).abs() < 1e-9);
    assert!((ads - 100.0 * sight.fov_scale).abs() < 1e-9);
    assert!(ads < hip);
}

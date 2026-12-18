//! Additional land plays, mana replacement and choosing a single color for dynamic output.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const G: Mana = [0, 0, 0, 0, 1, 0];
const U: Mana = [0, 1, 0, 0, 0, 0];
const C: Mana = [0, 0, 0, 0, 0, 1];
fn tap(card: CardId, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        production,
        payment: [0; 6],
        counter_payment: Counters::default(),
    }
}

#[test]
fn dryad_adds_exactly_one_play_and_five_basic_types_to_only_your_lands() {
    let mut g = scenario(P);
    let cave = put(&mut g, P, "Hidden Courtyard", Zone::Battlefield);
    let enemy = put(&mut g, P.other(), "Forest", Zone::Battlefield);
    let lands = ["Unknown Shores", "Forest", "Island"].map(|name| put(&mut g, P, name, Zone::Hand));
    branch(&mut g, Action::PlayLand { card: lands[0] });
    reject(&mut g, Action::PlayLand { card: lands[1] });
    let dryad = put(&mut g, P, "Dryad of the Ilysian Grove", Zone::Hand);
    cast(&mut g, dryad, None);
    settle(&mut g);
    assert_eq!(stats(&g, dryad), (2, 4));
    branch(&mut g, Action::PlayLand { card: lands[1] });
    reject(&mut g, Action::PlayLand { card: lands[2] });
    assert!(g.has_subtype(cave, "Cave"));
    assert!(!g.has_subtype(enemy, "Island"));
    for name in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        for land in [cave, lands[0], lands[1]] {
            assert!(g.has_subtype(land, name), "{name}");
        }
    }
    let grantor = g.object_ref(lands[0]);
    let blue = Action::TapGrantedMana {
        card: lands[0],
        grantor,
        production: U,
    };
    let before = g.state.players[P.index()].mana[1];
    let mut child = g.clone();
    branch(&mut child, blue.clone());
    assert_eq!(child.state.players[P.index()].mana[1], before + 1);
    assert!(g.legal_actions().contains(&tap(lands[0], C)));
    g.move_object(dryad, Zone::Exile);
    reject(&mut g, blue);
    reject(&mut g, Action::PlayLand { card: lands[2] });
    assert!(!g.has_subtype(cave, "Forest"));
    assert!(g.has_subtype(cave, "Cave"));
}

#[test]
fn shores_can_produce_colorless_but_cannot_pay_its_own_filter_cost() {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Unknown Shores", Zone::Hand);
    branch(&mut g, Action::PlayLand { card: land });
    assert!(!g.object_view(land).tapped);
    g.state.players[P.index()].mana = [0; 6];
    assert!(!g.legal_actions().iter().any(|a|matches!(a,Action::ActivateMana{card,ability:1,..}|Action::AnnounceMana{card,ability:1,..} if *card==land)));
    let mut colorless = g.clone();
    branch(&mut colorless, tap(land, C));
    assert_eq!(colorless.state.players[P.index()].mana, C);
    g.state.players[P.index()].mana = C;
    for color in 0..5 {
        let mut copy = g.clone();
        let mut wanted = [0; 6];
        wanted[color] = 1;
        let activation = copy
            .legal_actions()
            .into_iter()
            .find(|action| match action {
                Action::ActivateMana {
                    card,
                    ability: 1,
                    production,
                    ..
                } => *card == land && *production == wanted,
                Action::AnnounceMana {
                    card,
                    ability: 1,
                    production,
                    ..
                } => *card == land && [wanted, [0; 6]].contains(production),
                _ => false,
            })
            .unwrap();
        branch(&mut copy, activation);
        if matches!(copy.state.pending, Pending::PayCosts { .. }) {
            pay(&mut copy);
        }
        if matches!(copy.state.pending, Pending::EffectMana { .. }) {
            branch(&mut copy, Action::ChooseMana { production: wanted });
        }
        assert_eq!(copy.state.players[P.index()].mana, wanted);
        assert!(copy.object_view(land).tapped);
    }
}

#[test]
fn caryatid_checks_its_own_power_and_ancient_multiplies_payment_mana() {
    let mut g = scenario(P);
    let plant = put(&mut g, P, "Ilysian Caryatid", Zone::Battlefield);
    let opposing = put(&mut g, P.other(), "Nyxbloom Ancient", Zone::Battlefield);
    assert_eq!(stats(&g, plant), (1, 1));
    assert!(g.keywords(opposing).contains(Keywords::TRAMPLE));
    g.state.players[P.index()].mana = [0; 6];
    let two = [0, 0, 0, 0, 2, 0];
    reject(&mut g, tap(plant, two));
    let mut one = g.clone();
    branch(&mut one, tap(plant, U));
    assert_eq!(one.state.players[P.index()].mana, U);
    g.add_counter(plant, CounterKind::PlusOne, 3);
    let mut grown = g.clone();
    reject(&mut grown, tap(plant, [0, 1, 0, 0, 1, 0]));
    branch(&mut grown, tap(plant, two));
    assert_eq!(grown.state.players[P.index()].mana, two);
    let spell = put(&mut g, P, "Nyxborn Colossus", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: spell });
    let ancient = put(&mut g, P, "Nyxbloom Ancient", Zone::Battlefield);
    assert_eq!(stats(&g, ancient), (5, 5));
    branch(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, tap(plant, [0, 2, 0, 0, 0, 0]));
    branch(&mut g, tap(plant, two));
    assert_eq!(g.state.players[P.index()].mana, [0, 0, 0, 0, 6, 0]);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
    put(&mut g, P, "Nyxbloom Ancient", Zone::Battlefield);
    let shores = put(&mut g, P, "Unknown Shores", Zone::Battlefield);
    branch(&mut g, tap(shores, C));
    assert_eq!(g.state.players[P.index()].mana[5], 9);
}

#[test]
fn lotus_enters_tapped_and_samples_the_chosen_color_including_zero_and_each_altar() {
    let mut g = scenario(P);
    let lotus = put(&mut g, P, "Nyx Lotus", Zone::Hand);
    cast(&mut g, lotus, None);
    settle(&mut g);
    assert!(g.object_view(lotus).tapped);
    reject(&mut g, tap(lotus, [0; 6]));
    g.untap_objects(&[lotus], untap_rules::UntapCause::Effect);
    g.state.players[P.index()].mana = [0; 6];
    put(&mut g, P, "Nyxborn Colossus", Zone::Battlefield);
    put(
        &mut g,
        P.other(),
        "Altar of the Pantheon",
        Zone::Battlefield,
    );
    let mut zero = g.clone();
    branch(&mut zero, tap(lotus, [0; 6]));
    assert_eq!(zero.state.players[P.index()].mana, [0; 6]);
    assert!(zero.object_view(lotus).tapped);
    for _ in 0..2 {
        put(&mut g, P, "Altar of the Pantheon", Zone::Battlefield);
    }
    reject(&mut g, tap(lotus, G));
    for color in 0..5 {
        let mut child = g.clone();
        let mut production = [0; 6];
        production[color] = if color == 4 { 5 } else { 2 };
        branch(&mut child, tap(lotus, production));
        assert_eq!(child.state.players[P.index()].mana, production);
    }
}

#[test]
fn altars_life_gain_is_immediate_and_at_most_one_per_activation() {
    let mut g = scenario(P);
    let altar = put(&mut g, P, "Altar of the Pantheon", Zone::Battlefield);
    put(
        &mut g,
        P.other(),
        "Shigeki, Jukai Visionary",
        Zone::Battlefield,
    );
    put(&mut g, P, "Nyxborn Colossus", Zone::Battlefield);
    g.state.players[P.index()].mana = [0; 6];
    for condition in [
        None,
        Some("Shigeki, Jukai Visionary"),
        Some("Masked Vandal"),
    ] {
        let mut child = g.clone();
        if let Some(name) = condition {
            put(&mut child, P, name, Zone::Battlefield);
        }
        for color in 0..5 {
            let mut copy = child.clone();
            let mut production = [0; 6];
            production[color] = 1;
            branch(&mut copy, tap(altar, production));
            assert_eq!(copy.state.players[P.index()].mana, production);
            assert_eq!(
                copy.state.players[P.index()].life,
                if condition.is_some() { 21 } else { 20 }
            );
            assert!(copy.state.stack.is_empty());
        }
    }
}

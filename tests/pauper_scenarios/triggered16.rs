//! Protection uses effective source types and colors. Color choices resolve on the stack.
use crate::flows::{advance, apply_raw_and_index, attack, choose_targets, resolve, start_step};
use crate::keywords::pass_pair;
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn artifacts_cannot_equip_or_block_protected_creatures() {
    for (name, key) in [
        ("Angelic Curator", Keywords::FLYING),
        ("Nacatl Savage", Keywords::NONE),
        ("Tel-Jilad Archers", Keywords::REACH),
        ("Tel-Jilad Chosen", Keywords::NONE),
        ("Tel-Jilad Outrider", Keywords::NONE),
        ("Yavimaya Scion", Keywords::NONE),
    ] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, name, Zone::Battlefield);
        let gear = put(&mut g, P, "Swiftfoot Boots", Zone::Battlefield);
        let blocker = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
        let angel = put(&mut g, Q, "Serra Angel", Zone::Battlefield);
        if key != Keywords::NONE {
            assert!(g.keywords(attacker).contains(key), "{name}");
        }
        assert!(
            !g.equipment_can_attach(g.object_ref(gear), g.object_ref(attacker)),
            "{name}"
        );
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        reject(&mut g, Action::Block { attacker, blocker });
        act(
            &mut g,
            Action::Block {
                attacker,
                blocker: angel,
            },
        );
    }
}

#[test]
fn first_wing_rejects_auras() {
    let mut g = scenario(P);
    let griffin = put(&mut g, Q, "Azorius First-Wing", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    assert!(g.keywords(griffin).contains(Keywords::FLYING));
    let card = put(&mut g, P, "Cooped Up", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(griffin),
        },
    );
    choose_targets(&mut g, &[Target::Card(bear)]);
    pay(&mut g);
    resolve(&mut g);
    assert_eq!(
        g.state.objects[card as usize].attached_to,
        Some(g.object_ref(bear))
    );
}

#[test]
fn guardian_stops_only_monocolored_sources() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Guardian of the Guildpact", Zone::Battlefield);
    let mono = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let colorless = put(&mut g, Q, "Gingerbrute", Zone::Battlefield);
    let multi = put(&mut g, Q, "Azorius First-Wing", Zone::Battlefield);
    attack(&mut g, attacker);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut g,
        Action::Block {
            attacker,
            blocker: mono,
        },
    );
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: colorless,
        },
    );
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: multi,
        },
    );
}

#[test]
fn midvast_chooses_protection_on_resolution() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Goblin Piker", Zone::Battlefield);
    play(&mut g, "Midvast Protector");
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    choose_targets(&mut g, &[Target::Card(bear)]);
    assert!(!g.keywords(bear).contains(Keywords::PROTECTION_RED));
    pass_pair(&mut g);
    apply_raw_and_index(
        &mut g,
        Action::ChooseResolutionColor {
            color: ChoiceColor::Red,
        },
    );
    resolve(&mut g);
    assert!(g.keywords(bear).contains(Keywords::PROTECTION_RED));
    let card = put(&mut g, P, "Shock", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    choose_targets(&mut g, &[Target::Card(foe)]);
    pay(&mut g);
    resolve(&mut g);
    assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
    start_step(&mut g, Step::End);
    pass_pair(&mut g);
    assert!(!g.keywords(bear).contains(Keywords::PROTECTION_RED));
}

#[test]
fn merrow_can_respond_and_change_any_permanents_colors() {
    let mut g = scenario(Q);
    let land = put(&mut g, Q, "Swamp", Zone::Battlefield);
    act(&mut g, Action::Pass);
    play(&mut g, "Prismwake Merrow");
    pass_pair(&mut g);
    choose_targets(&mut g, &[Target::Card(land)]);
    pass_pair(&mut g);
    reject(&mut g, Action::ChooseResolutionColors { colors: 0 });
    apply_raw_and_index(&mut g, Action::ChooseResolutionColors { colors: 9 });
    resolve(&mut g);
    assert_eq!(g.object_view(land).colors, 9);
    start_step(&mut g, Step::End);
    pass_pair(&mut g);
    assert_eq!(g.object_view(land).colors, 0);
}

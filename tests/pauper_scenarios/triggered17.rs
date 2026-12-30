//! Turn-up events, untargeted returns and filtered entry triggers.
use crate::flows::{advance, apply_raw_and_index, resolve, tokens};
use crate::keywords::{pass_pair, triggered};
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn either_players_face_up_event_triggers_farseer_and_valesk() {
    for name in ["Aven Farseer", "Bonethorn Valesk"] {
        for controller in [P, Q] {
            let mut g = scenario(P);
            let source = put(&mut g, controller, name, Zone::Battlefield);
            let hidden = put(&mut g, P, "Grizzly Bears", Zone::Library);
            g.cloak_library_top(P, P);
            assert!(!g.advance_entries());
            assert!(g.state.pending_triggers.is_empty());
            choose(
                &mut g,
                |a| matches!(a, Action::BeginFaceUp { object,.. } if object.card==hidden),
            );
            choose(&mut g, |a| matches!(a, Action::PayFaceUp { .. }));
            if name == "Aven Farseer" {
                resolve(&mut g);
                assert!(g.keywords(source).contains(Keywords::FLYING));
                assert_eq!(g.counter_count(source, CounterKind::PlusOne), 1);
                assert_eq!(g.counter_count(hidden, CounterKind::PlusOne), 0);
            } else {
                triggered(&mut g, &[Target::Player(controller.other())]);
                assert_eq!(g.state.players[controller.other().index()].life, 19);
            }
        }
    }
}

#[test]
fn pioneer_can_decline_and_only_another_controlled_snow_permanent_triggers_cancrix() {
    for (land, start, remaining) in [
        ("Snow-Covered Forest", 8, 6),
        ("Snow-Covered Forest", 1, 1),
        ("Forest", 8, 8),
    ] {
        let mut g = scenario(P);
        while g.library_card_count(Q) > start {
            let id = *g.state.players[Q.index()].library.last().unwrap();
            g.move_object(id, Zone::Exile);
        }
        let crab = play(&mut g, "Iceberg Cancrix");
        resolve(&mut g);
        assert!(g.object_view(crab).snow);
        put(&mut g, Q, "Iceberg Cancrix", Zone::Battlefield);
        let basic = put(&mut g, P, land, Zone::Hand);
        let excluded = put(&mut g, P, "Evolving Wilds", Zone::Hand);
        play(&mut g, "Elvish Pioneer");
        advance(&mut g, |g| {
            g.legal_actions().contains(&Action::DeclineHandEntry)
        });
        let object = g.object_ref(excluded);
        reject(&mut g, Action::PutHandPermanent { object });
        assert!(g.observe(Q).effect_choice.is_none());
        let mut declined = g.clone();
        act(&mut declined, Action::DeclineHandEntry);
        resolve(&mut declined);
        assert_eq!(declined.object_view(basic).zone, Zone::Hand);
        let object = g.object_ref(basic);
        apply_raw_and_index(&mut g, Action::PutHandPermanent { object });
        if land == "Snow-Covered Forest" {
            triggered(&mut g, &[Target::Player(Q)]);
        } else {
            resolve(&mut g);
        }
        assert!(g.on_battlefield(basic));
        assert!(g.object_view(basic).tapped);
        assert_eq!(g.state.players[Q.index()].library.len(), remaining);
    }
}

#[test]
fn nightblade_tracks_each_controlled_token_leaving_for_any_zone() {
    let mut g = scenario(P);
    let source = play(&mut g, "Nadier's Nightblade");
    resolve(&mut g);
    let treasure = Card::from_catalogue_id(5302);
    for (player, after) in [(Q, 0), (P, 1)] {
        g.create_tokens(player, treasure, 1, false);
        let id = tokens(&g, player, treasure)[0];
        g.move_object(id, Zone::Exile);
        resolve(&mut g);
        assert_eq!(g.state.players[P.index()].life, 20 + after);
        assert_eq!(g.state.players[Q.index()].life, 20 - after);
    }
    play(&mut g, "Goblin Gathering");
    resolve(&mut g);
    play(&mut g, "Day of Judgment");
    resolve(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    assert_eq!(g.state.players[P.index()].life, 23);
    assert_eq!(g.state.players[Q.index()].life, 17);
}

#[test]
fn random_returns_are_filtered_and_sleuth_checks_morbid() {
    for (name, second) in [
        ("Ghoulraiser", "Diregraf Ghoul"),
        ("Woodland Sleuth", "Grizzly Bears"),
    ] {
        let mut g = scenario(P);
        let first = put(&mut g, P, "Walking Corpse", Zone::Graveyard);
        let second = put(&mut g, P, second, Zone::Graveyard);
        let excluded = put(&mut g, P, "Island", Zone::Graveyard);
        let foreign = put(&mut g, Q, "Walking Corpse", Zone::Graveyard);
        if name == "Woodland Sleuth" {
            let mut no_death = g.clone();
            play(&mut no_death, name);
            resolve(&mut no_death);
            assert_eq!(no_death.hand_count(P), 0);
            let victim = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
            g.move_object(victim, Zone::Graveyard);
        } else {
            put(&mut g, P, "Grizzly Bears", Zone::Graveyard);
        }
        play(&mut g, name);
        pass_pair(&mut g);
        act(&mut g, Action::Pass);
        apply_raw_and_index(&mut g, Action::Pass);
        assert_eq!(g.hand_count(P), 1, "{name}");
        assert_ne!(
            g.object_view(first).zone,
            g.object_view(second).zone,
            "{name}"
        );
        for id in [excluded, foreign] {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn mandatory_returns_offer_self_and_either_color_without_targeting() {
    for (name, first, second, wrong, keyword) in [
        (
            "Horned Kavu",
            "Hill Giant",
            "Grizzly Bears",
            "Serra Angel",
            Keywords::NONE,
        ),
        (
            "Silver Drake",
            "Serra Angel",
            "Merfolk of the Pearl Trident",
            "Hill Giant",
            Keywords::FLYING,
        ),
        (
            "Steel Leaf Paladin",
            "Grizzly Bears",
            "Serra Angel",
            "Hill Giant",
            Keywords::FIRST_STRIKE,
        ),
    ] {
        let mut g = scenario(P);
        let a = put(&mut g, P, first, Zone::Battlefield);
        let b = put(&mut g, P, second, Zone::Battlefield);
        let wrong = put(&mut g, P, wrong, Zone::Battlefield);
        let enemy = put(&mut g, Q, first, Zone::Battlefield);
        let source = play(&mut g, name);
        advance(&mut g, |g| {
            matches!(g.state.pending, Pending::EffectChoice { .. })
        });
        assert!(g.keywords(source).contains(keyword), "{name}");
        for id in [wrong, enemy] {
            let object = g.object_ref(id);
            reject(&mut g, Action::ChooseEffectObject { object });
        }
        reject(&mut g, Action::ChooseOptional { accept: false });
        let menu = g.observe(P).effect_choice.unwrap();
        assert_eq!(menu.kind, EffectChoiceKind::ReturnToHand);
        assert_eq!(menu.candidates.len(), 3, "{name}");
        for id in [source, a, b] {
            let mut branch = g.clone();
            let object = branch.object_ref(id);
            apply_raw_and_index(&mut branch, Action::ChooseEffectObject { object });
            assert_eq!(branch.object_view(id).zone, Zone::Hand, "{name}");
        }
    }
}

#[test]
fn scout_and_kavu_count_matching_opposing_creatures_once_each() {
    for name in ["Honorable Scout", "Pygmy Kavu"] {
        let mut g = scenario(P);
        put(&mut g, P, "Walking Corpse", Zone::Battlefield);
        for card in [
            "Walking Corpse",
            "Dreadhorde Butcher",
            "Hill Giant",
            "Grizzly Bears",
        ] {
            put(&mut g, Q, card, Zone::Battlefield);
        }
        play(&mut g, name);
        if name == "Honorable Scout" {
            triggered(&mut g, &[Target::Player(Q)]);
            assert_eq!(g.state.players[P.index()].life, 26);
        } else {
            resolve(&mut g);
            assert_eq!(g.hand_count(P), 2);
        }
    }
}

#[test]
fn victim_reveals_the_devotion_or_faerie_count_then_controller_discards() {
    for name in ["Disciple of Phenax", "Thieving Sprite"] {
        let mut g = scenario(P);
        if name == "Thieving Sprite" {
            put(&mut g, P, name, Zone::Battlefield);
        }
        let cards = ["Forest", "Island", "Plains"].map(|n| put(&mut g, Q, n, Zone::Hand));
        let source = play(&mut g, name);
        pass_pair(&mut g);
        if name == "Thieving Sprite" {
            assert!(g.keywords(source).contains(Keywords::FLYING));
        }
        assert!(g.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Player(P)
        }));
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        pass_pair(&mut g);
        assert_eq!(g.actor(), Some(Q));
        assert_eq!(g.observe(Q).hand_choice.unwrap().required, 2);
        assert!(g.observe(P).hand_choice.is_none());
        let [first, second, withheld] = cards.map(|id| Action::ChooseHandCard {
            object: Some(g.object_ref(id)),
        });
        apply_raw_and_index(&mut g, first);
        act(&mut g, second.clone());
        assert_eq!(g.actor(), Some(P));
        reject(&mut g, withheld);
        apply_raw_and_index(&mut g, second);
        assert_eq!(g.object_view(cards[1]).zone, Zone::Graveyard);
        assert_eq!(g.object_view(cards[2]).zone, Zone::Hand);
    }
}

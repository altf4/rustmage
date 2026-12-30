//! Search, selection, hidden information, sacrifice and discard events.
use crate::flows::{advance, attack, resolve};
use crate::keywords::{pass_pair, pay_activation, triggered};
use crate::support::*;
use crate::triggered::play;
use crate::triggered2::event;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn finish_search(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(g, Action::FinishSearch);
    }
}

#[test]
fn search_triggers_use_the_specific_filter_limit_and_destination() {
    for (name, find, count, death, play_land) in [
        ("Squadron Hawk", "Squadron Hawk", 3, false, false),
        ("Daru Cavalier", "Daru Cavalier", 1, false, false),
        ("Howling Wolf", "Howling Wolf", 3, false, false),
        ("Screaming Seahawk", "Screaming Seahawk", 1, false, false),
        ("Skyshroud Sentinel", "Skyshroud Sentinel", 3, false, false),
        ("Welkin Hawk", "Welkin Hawk", 1, true, false),
        ("Gatecreeper Vine", "Island", 1, false, false),
        ("Goblin Matron", "Woodland Changeling", 1, false, false),
        ("Pilgrim's Eye", "Mountain", 1, false, false),
        ("Self-Assembler", "Self-Assembler", 1, false, false),
        ("Trinket Mage", "Ornithopter", 1, false, false),
        ("Wirewood Herald", "Woodland Changeling", 1, true, false),
        ("Farhaven Elf", "Mountain", 1, false, true),
        ("Kor Cartographer", "Plains", 1, false, true),
        ("Ondu Giant", "Island", 1, false, true),
        ("Primal Druid", "Island", 1, true, true),
        ("Quirion Trailblazer", "Swamp", 1, false, true),
        ("Silverglade Elemental", "Forest", 1, false, true),
        ("Viridian Emissary", "Mountain", 1, true, true),
        ("Wild Wanderer", "Island", 1, false, true),
    ] {
        let mut g = scenario(P);
        let found: Vec<_> = (0..count)
            .map(|_| put(&mut g, P, find, Zone::Library))
            .collect();
        let extra = put(&mut g, P, find, Zone::Library);
        let wrong = put(&mut g, P, "Bear Cub", Zone::Library);
        event(&mut g, name, death);
        if death {
            g.prepare_triggers();
        } else {
            pass_pair(&mut g);
        }
        pass_pair(&mut g);
        let mut decline = g.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        resolve(&mut decline);
        assert_eq!(decline.object_view(found[0]).zone, Zone::Library);
        act(&mut g, Action::ChooseOptional { accept: true });
        reject(&mut g, Action::ChooseSearch { card: wrong });
        for &card in &found {
            act(&mut g, Action::ChooseSearch { card });
        }
        reject(&mut g, Action::ChooseSearch { card: extra });
        finish_search(&mut g);
        resolve(&mut g);
        for id in found {
            if play_land {
                assert!(g.on_battlefield(id), "{name}");
                assert_eq!(
                    g.object_view(id).tapped,
                    name != "Silverglade Elemental",
                    "{name}"
                );
            } else {
                assert_eq!(g.object_view(id).zone, Zone::Hand, "{name}");
                assert!(
                    g.observe(Q).known_hand.contains(&g.object_ref(id)),
                    "{name}"
                );
            }
        }
        assert_eq!(g.object_view(extra).zone, Zone::Library);
    }
}

#[test]
fn damage_can_start_a_land_search() {
    for name in ["Centaur Rootcaster", "Hunting Cheetah"] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let card = put(&mut g, P, "Forest", Zone::Library);
        attack(&mut g, id);
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        pass_pair(&mut g);
        act(&mut g, Action::ChooseOptional { accept: true });
        act(&mut g, Action::ChooseSearch { card });
        finish_search(&mut g);
        resolve(&mut g);
        if name == "Hunting Cheetah" {
            assert_eq!(g.object_view(card).zone, Zone::Hand);
        } else {
            assert!(g.on_battlefield(card) && g.object_view(card).tapped);
        }
    }
}

#[test]
fn searching_for_another_sentinel_can_be_paid_or_declined() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Llanowar Sentinel", Zone::Library);
    play(&mut g, "Llanowar Sentinel");
    pass_pair(&mut g);
    pass_pair(&mut g);
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    act(&mut g, Action::ChooseSearch { card });
    finish_search(&mut g);
    pass_pair(&mut g);
    act(&mut g, Action::DeclineResolutionMana);
    resolve(&mut g);
    assert!(g.on_battlefield(card) && !g.object_view(card).tapped);
}

#[test]
fn scry_and_surveil_expose_the_printed_number_of_cards() {
    for (name, count) in [
        ("Augury Owl", 3),
        ("Grey Havens Navigator", 1),
        ("Naga Oracle", 3),
        ("Serum Visionary", 2),
    ] {
        let mut g = scenario(P);
        play(&mut g, name);
        pass_pair(&mut g);
        pass_pair(&mut g);
        assert_eq!(
            g.state.players[P.index()].cards_drawn_this_turn,
            u64::from(name == "Serum Visionary")
        );
        let mut picked = Vec::new();
        for _ in 0..count {
            let destination = if name == "Naga Oracle" {
                LibraryDestination::Graveyard
            } else {
                LibraryDestination::Bottom
            };
            let action = g
                .legal_actions()
                .into_iter()
                .find(|a| matches!(a,Action::ArrangeLibrary{destination:d,..}if *d==destination))
                .unwrap();
            if let Action::ArrangeLibrary { card, .. } = action {
                picked.push(card);
            }
            act(&mut g, action);
        }
        resolve(&mut g);
        for id in picked {
            if name == "Naga Oracle" {
                assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            } else {
                assert!(
                    g.state.players[P.index()]
                        .library
                        .iter()
                        .take(count)
                        .any(|&card| card == id)
                );
            }
        }
    }
}

fn finish_selection(g: &mut Game) {
    for _ in 0..10 {
        let Some(action) = g.legal_actions().into_iter().find(|a| {
            matches!(
                a,
                Action::FinishLibrarySelection
                    | Action::OrderLibraryBottom { .. }
                    | Action::ArrangeLibrary { .. }
            )
        }) else {
            break;
        };
        act(g, action);
    }
}

#[test]
fn private_reordering_preserves_the_unseen_cards() {
    for name in [
        "Sage Aven",
        "Sage of Epityr",
        "Sage Owl",
        "Spire Owl",
        "Pondering Mage",
    ] {
        let count = if name == "Pondering Mage" { 3 } else { 4 };
        let mut g = scenario(P);
        let mut cards: Vec<_> = ["Island", "Swamp", "Plains", "Mountain"]
            .into_iter()
            .take(count)
            .map(|land| put(&mut g, P, land, Zone::Library))
            .collect();
        play(&mut g, name);
        pass_pair(&mut g);
        pass_pair(&mut g);
        assert_eq!(
            g.observe(P).library_selection.unwrap().remaining.len(),
            count
        );
        assert!(g.observe(Q).library_selection.is_none());
        for &card in &cards {
            if g.legal_actions().contains(&Action::SelectLibrary { card }) {
                crate::flows::apply_raw_and_index(&mut g, Action::SelectLibrary { card });
            }
        }
        finish_selection(&mut g);
        if name == "Pondering Mage" {
            act(&mut g, Action::ChooseOptional { accept: false });
            assert_eq!(g.object_view(cards.remove(0)).zone, Zone::Hand);
        }
        resolve(&mut g);
        let ordered: Vec<_> = g.state.players[P.index()]
            .library
            .iter()
            .rev()
            .take(cards.len())
            .copied()
            .collect();
        assert_eq!(ordered, cards, "{name}");
        assert!(g.observe(Q).known_library_top[P.index()].is_none());
    }
}

#[test]
fn exploring_a_land_or_a_nonland() {
    for name in [
        "Brazen Buccaneers",
        "Dire Fleet Interloper",
        "Queen's Agent",
        "Siren Lookout",
    ] {
        for land in [false, true] {
            let mut g = scenario(P);
            let top = put(
                &mut g,
                P,
                if land { "Island" } else { "Shock" },
                Zone::Library,
            );
            let id = play(&mut g, name);
            pass_pair(&mut g);
            pass_pair(&mut g);
            if !land {
                let object = g.object_ref(top);
                let mut keep = g.clone();
                act(
                    &mut keep,
                    Action::ChooseExplore {
                        object,
                        graveyard: false,
                    },
                );
                resolve(&mut keep);
                assert_eq!(keep.state.players[P.index()].library.last(), Some(&top));
                act(
                    &mut g,
                    Action::ChooseExplore {
                        object,
                        graveyard: true,
                    },
                );
            }
            resolve(&mut g);
            assert_eq!(
                g.object_view(id).counters.plus_one,
                if land { 0 } else { 1 }
            );
            assert_eq!(
                g.object_view(top).zone,
                if land { Zone::Hand } else { Zone::Graveyard }
            );
        }
    }
}

#[test]
fn looking_at_a_hand_or_a_library_top_is_private() {
    for name in [
        "Dewdrop Spy",
        "Merfolk Observer",
        "Ingenious Thief",
        "Talas Explorer",
        "Telepathic Spies",
        "Wanderguard Sentry",
    ] {
        let mut g = scenario(P);
        let secret = put(&mut g, Q, "Island", Zone::Hand);
        let top = put(&mut g, Q, "Shock", Zone::Library);
        play(&mut g, name);
        pass_pair(&mut g);
        if matches!(
            name,
            "Talas Explorer" | "Telepathic Spies" | "Wanderguard Sentry"
        ) {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(P),
                },
            );
        }
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        pass_pair(&mut g);
        if matches!(name, "Dewdrop Spy" | "Merfolk Observer") {
            let seen = g.observe(P).known_library_top[Q.index()].unwrap();
            assert_eq!(seen.card, Card::from_name("Shock").unwrap());
            assert_eq!(seen.object, RevealedLibraryCard::FACE_ONLY);
            assert!(g.observe(Q).known_library_top[Q.index()].is_none());
        } else {
            let choice = g.observe(P).hand_choice.unwrap();
            assert_eq!(choice.kind, HandChoiceKind::LookOnly);
            assert!(
                choice
                    .inspected_cards
                    .unwrap()
                    .iter()
                    .any(|o| o.id == secret)
            );
            assert!(g.observe(Q).hand_choice.is_none());
            act(&mut g, Action::ChooseHandCard { object: None });
        }
        resolve(&mut g);
        assert_eq!(g.object_view(secret).zone, Zone::Hand);
        assert_eq!(g.object_view(top).zone, Zone::Library);
    }
}

#[test]
fn selection_moves_the_pick_and_the_remaining_cards() {
    for (name, look, pick, bottom) in [
        ("Sea Gate Oracle", 2, "Shock", true),
        ("Tower Geist", 2, "Shock", false),
        ("Faerie Mechanist", 3, "Manakin", true),
        ("Satyr Wayfinder", 4, "Plains", false),
    ] {
        let mut g = scenario(P);
        let others: Vec<_> = (1..look)
            .map(|_| put(&mut g, P, "Bear Cub", Zone::Library))
            .collect();
        let card = put(&mut g, P, pick, Zone::Library);
        play(&mut g, name);
        pass_pair(&mut g);
        pass_pair(&mut g);
        let choice = g.observe(P).library_selection.unwrap();
        assert_eq!(choice.remaining.len(), look);
        assert_eq!(choice.public, name == "Satyr Wayfinder");
        if matches!(name, "Faerie Mechanist" | "Satyr Wayfinder") {
            reject(&mut g, Action::SelectLibrary { card: others[0] });
        }
        act(&mut g, Action::SelectLibrary { card });
        finish_selection(&mut g);
        resolve(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Hand, "{name}");
        for id in others {
            if bottom {
                assert!(
                    g.state.players[P.index()]
                        .library
                        .iter()
                        .take(look - 1)
                        .any(|&c| c == id)
                );
            } else {
                assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            }
        }
    }
}

#[test]
fn discarding_affects_only_the_specified_hands() {
    for (name, death, ours, theirs, aimed) in [
        ("Black Cat", true, false, true, true),
        ("Deadbridge Shaman", true, false, true, true),
        ("Elvish Doomsayer", true, false, true, false),
        ("Exiled Boggart", true, true, false, false),
        ("Liliana's Specter", false, false, true, false),
        ("Miasmic Mummy", false, true, true, false),
        ("Rottenheart Ghoul", true, false, true, true),
        ("Rotting Rats", false, true, true, false),
        ("Screeching Buzzard", true, false, true, false),
        ("Serum Raker", true, true, true, false),
        ("Sibsig Icebreakers", false, true, true, false),
        ("Spellgorger Barbarian", false, true, false, false),
    ] {
        let mut g = scenario(P);
        let first = put(&mut g, P, "Island", Zone::Hand);
        let second = put(&mut g, Q, "Forest", Zone::Hand);
        let id = event(&mut g, name, death);
        triggered(&mut g, aimed.then_some(Target::Player(Q)).as_slice());
        for (card, discarded) in [(first, ours), (second, theirs)] {
            assert_eq!(
                g.object_view(card).zone,
                if discarded {
                    Zone::Graveyard
                } else {
                    Zone::Hand
                },
                "{name}"
            );
        }
        if name == "Spellgorger Barbarian" {
            g.move_object(id, Zone::Exile);
            resolve(&mut g);
            assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
        }
        if name == "Rotting Rats" {
            let extra = put(&mut g, Q, "Plains", Zone::Hand);
            g.move_object(id, Zone::Graveyard);
            pay_activation(&mut g, id, 0, [0, 0, 1, 0, 0, 1], None);
            triggered(&mut g, &[]);
            assert!(g.object_view(id).exile_on_exit);
            assert_eq!(g.object_view(extra).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn sacrifices_let_the_correct_players_choose() {
    for (name, exit, land, us, them) in [
        ("Accursed Marauder", false, false, true, true),
        ("Abyssal Gatekeeper", true, false, true, true),
        ("Accursed Centaur", false, false, true, false),
        ("Akki Blizzard-Herder", true, true, true, true),
        ("Chain Devil", false, false, true, true),
        ("Fleshbag Marauder", false, false, true, true),
        ("Foul Spirit", false, true, true, false),
        ("Goblin Firebug", true, true, true, false),
        ("Phyrexian War Beast", true, true, true, false),
        ("Predatory Nightstalker", false, false, false, true),
        ("Servant of Volrath", true, false, true, false),
        ("Slum Reaper", false, false, true, true),
    ] {
        let mut g = scenario(P);
        let candidate = if land { "Forest" } else { "Bear Cub" };
        let a = put(&mut g, P, candidate, Zone::Battlefield);
        let b = put(&mut g, Q, candidate, Zone::Battlefield);
        let token = if matches!(name, "Accursed Marauder" | "Chain Devil") {
            play(&mut g, "Attended Knight");
            resolve(&mut g);
            Some(crate::flows::tokens(&g, P, Card::from_catalogue_id(5318))[0])
        } else {
            None
        };
        event(&mut g, name, exit);
        if exit {
            g.prepare_triggers();
        } else {
            pass_pair(&mut g);
        }
        if name == "Predatory Nightstalker" {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(Q),
                },
            );
        }
        pass_pair(&mut g);
        if name == "Predatory Nightstalker" {
            act(&mut g, Action::ChooseOptional { accept: true });
        }
        if let Some(id) = token {
            let object = g.object_ref(id);
            reject(&mut g, Action::Sacrifice { object });
        }
        for (id, must) in [(a, us), (b, them)] {
            if must {
                let object = g.object_ref(id);
                act(&mut g, Action::Sacrifice { object });
            }
        }
        resolve(&mut g);
        assert_eq!(g.on_battlefield(a), !us, "{name}");
        assert_eq!(g.on_battlefield(b), !them, "{name}");
        assert_eq!(
            g.state.players[P.index()].life,
            if name == "Phyrexian War Beast" {
                19
            } else {
                20
            }
        );
    }
}

#[test]
fn returning_a_permanent_is_a_choice_at_resolution() {
    for name in [
        "Kor Skyfisher",
        "Ambush Krotiq",
        "Ancestral Statue",
        "Aviary Mechanic",
        "Dream Stalker",
        "Havengul Skaab",
        "Invasive Species",
        "Keymaster Rogue",
        "Noggle Bridgebreaker",
        "Shrieking Drake",
        "Storm Sculptor",
        "Whitemane Lion",
    ] {
        let mut g = scenario(P);
        let land = put(&mut g, P, "Forest", Zone::Battlefield);
        let friend = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let card = play(&mut g, name);
        pass_pair(&mut g);
        if name == "Havengul Skaab" {
            g.state.objects[card as usize].summoning_sick = false;
            attack(&mut g, card);
        }
        pass_pair(&mut g);
        if name == "Aviary Mechanic" {
            let mut declined = g.clone();
            act(&mut declined, Action::ChooseOptional { accept: false });
            resolve(&mut declined);
            assert!(declined.on_battlefield(friend));
            assert!(declined.on_battlefield(land));
            assert!(g.legal_actions().contains(&Action::ChooseEffectObject {
                object: g.object_ref(land),
            }));
        }
        let object = g.object_ref(foe);
        reject(&mut g, Action::ChooseEffectObject { object });
        if matches!(
            name,
            "Ambush Krotiq" | "Aviary Mechanic" | "Havengul Skaab" | "Invasive Species"
        ) {
            let object = g.object_ref(card);
            reject(&mut g, Action::ChooseEffectObject { object });
        }
        if matches!(
            name,
            "Ancestral Statue"
                | "Shrieking Drake"
                | "Storm Sculptor"
                | "Whitemane Lion"
                | "Keymaster Rogue"
        ) {
            let object = g.object_ref(land);
            reject(&mut g, Action::ChooseEffectObject { object });
        }
        let id = if matches!(
            name,
            "Noggle Bridgebreaker" | "Kor Skyfisher" | "Dream Stalker"
        ) {
            land
        } else {
            friend
        };
        let object = g.object_ref(id);
        act(&mut g, Action::ChooseEffectObject { object });
        resolve(&mut g);
        assert_eq!(g.object_view(id).zone, Zone::Hand, "{name}");
        assert!(g.on_battlefield(card));
    }
}

#[test]
fn exploit_requires_an_actual_sacrifice() {
    for name in [
        "Gurmag Drowner",
        "Infernal Captor",
        "Loathsome Curator",
        "Qarsi Sadist",
        "Sidisi's Faithful",
        "Silumgar Butcher",
        "Vulturous Aven",
    ] {
        let mut g = scenario(P);
        let food = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        g.state.objects[foe as usize].tapped = true;
        let card = put(&mut g, P, "Island", Zone::Library);
        play(&mut g, name);
        pass_pair(&mut g);
        pass_pair(&mut g);
        let mut skip = g.clone();
        act(&mut skip, Action::DeclineEffectPayment);
        resolve(&mut skip);
        assert!(skip.on_battlefield(food) && skip.on_battlefield(foe));
        assert_eq!(skip.state.players[P.index()].life, 20);
        let object = g.object_ref(food);
        act(&mut g, Action::Sacrifice { object });
        assert_eq!(g.object_view(food).zone, Zone::Graveyard);
        if name == "Gurmag Drowner" {
            pass_pair(&mut g);
            act(&mut g, Action::SelectLibrary { card });
            finish_selection(&mut g);
            resolve(&mut g);
            assert_eq!(g.object_view(card).zone, Zone::Hand);
            assert_eq!(g.state.players[P.index()].library.len(), 5);
            continue;
        }
        let aim = match name {
            "Qarsi Sadist" => Some(Target::Player(Q)),
            "Vulturous Aven" => None,
            _ => Some(Target::Card(foe)),
        };
        triggered(&mut g, aim.as_slice());
        match name {
            "Qarsi Sadist" => {
                assert_eq!(g.state.players[P.index()].life, 22);
                assert_eq!(g.state.players[Q.index()].life, 18);
            }
            "Vulturous Aven" => {
                assert_eq!(g.state.players[P.index()].life, 18);
                assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2);
            }
            "Infernal Captor" => {
                assert_eq!(g.object_view(foe).controller, P);
                assert!(!g.object_view(foe).tapped && g.keywords(foe).contains(Keywords::HASTE));
            }
            "Sidisi's Faithful" => assert_eq!(g.object_view(foe).zone, Zone::Hand),
            _ => assert_eq!(g.object_view(foe).zone, Zone::Graveyard),
        }
    }
}

#[test]
fn connive_on_entry_and_attack() {
    let mut g = scenario(P);
    let first = put(&mut g, P, "Shock", Zone::Hand);
    let second = put(&mut g, P, "Island", Zone::Hand);
    let card = play(&mut g, "Scurrilous Sentry");
    pass_pair(&mut g);
    pass_pair(&mut g);
    act(&mut g, Action::Discard { card: first });
    resolve(&mut g);
    assert_eq!(g.object_view(card).counters.plus_one, 1);
    g.state.objects[card as usize].summoning_sick = false;
    attack(&mut g, card);
    pass_pair(&mut g);
    act(&mut g, Action::Discard { card: second });
    resolve(&mut g);
    assert_eq!(g.object_view(card).counters.plus_one, 1);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2);
}

#[test]
fn damage_allows_a_proliferate_choice() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Urban Daggertooth", Zone::Battlefield);
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    g.state.players[Q.index()].poison_counters = 1;
    cast(&mut g, shock, Some(Target::Card(id)));
    pass_pair(&mut g);
    pass_pair(&mut g);
    act(&mut g, Action::ProliferatePlayer { player: Q });
    act(&mut g, Action::FinishProliferate);
    resolve(&mut g);
    assert_eq!(g.state.players[Q.index()].poison_counters, 2);
}

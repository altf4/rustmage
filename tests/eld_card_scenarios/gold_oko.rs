//! Supplemental green cards and the Trickster's planeswalker deck.
use crate::gold_support::*;

const TRICKSTER: &str = "Oko, the Trickster";

#[test]
fn tricksters_optional_counters_copy_protection_and_team_base_stats_use_separate_durations() {
    let mut g = scenario(P);
    let oko = summon(&mut g, TRICKSTER);
    let bear = field(&mut g, "Bear Cub");
    let giant = field(&mut g, "Hill Giant");
    let opposing = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let wrong = Action::ChooseTarget {
        target: Target::Card(opposing),
    };
    let loyalty = |g: &Game| g.counter_count(oko, CounterKind::Loyalty);
    assert_eq!(loyalty(&g), 4);
    for target in [None, Some(bear)] {
        let mut child = g.clone();
        act(&mut child, activate(oko, 0));
        reject(&mut child, wrong.clone());
        if let Some(id) = target {
            aim(&mut child, Target::Card(id));
        } else {
            branch(&mut child, Action::FinishTargets);
        }
        pay(&mut child);
        settle(&mut child);
        assert_eq!(loyalty(&child), 5);
        assert_eq!(
            child.counter_count(bear, CounterKind::PlusOne),
            if target.is_some() { 2 } else { 0 }
        );
        reject(&mut child, activate(oko, 0));
    }
    let mut copy = g.clone();
    act(&mut copy, activate(oko, 1));
    reject(&mut copy, wrong);
    aim(&mut copy, Target::Card(giant));
    pay(&mut copy);
    settle(&mut copy);
    assert_eq!(stats(&copy, oko), (3, 3));
    assert!(copy.object_view(oko).has_subtype("Giant"));
    for id in [oko, giant] {
        let card = hand(&mut copy, "Shock");
        cast(&mut copy, card, Some(Target::Card(id)));
        settle(&mut copy);
    }
    assert_eq!(copy.object_view(oko).damage, 0);
    assert_eq!(copy.object_view(giant).damage, 2);
    finish_turn(&mut copy);
    assert!(copy.object_view(oko).has_subtype("Oko"));
    assert_eq!(loyalty(&copy), 4);
    assert!(copy.observe(P).creature_damage_shields.is_empty());
    reject(&mut g, activate(oko, 2));
    g.add_counter(oko, CounterKind::Loyalty, 3);
    g.add_counter(bear, CounterKind::PlusOne, 1);
    use_ability(&mut g, oko, 2, None);
    settle(&mut g);
    assert_eq!(g.object_view(oko).zone, Zone::Graveyard);
    assert_eq!(stats(&g, bear), (11, 11));
    assert_eq!(stats(&g, giant), (10, 10));
    assert_eq!(stats(&g, opposing), (3, 3));
    for id in [bear, giant] {
        assert!(g.keywords(id).contains(Keywords::TRAMPLE));
    }
    let later = field(&mut g, "Bear Cub");
    assert_eq!(stats(&g, later), (2, 2));
    assert!(!g.keywords(later).contains(Keywords::TRAMPLE));
    finish_turn(&mut g);
    assert_eq!(stats(&g, bear), (3, 3));
    assert!(!g.keywords(giant).contains(Keywords::TRAMPLE));
}

#[test]
fn fink_needs_a_controlled_oko_only_when_activated() {
    let mut g = scenario(P);
    let fink = summon(&mut g, "Bramblefort Fink");
    g.state.players[0].mana = [0, 0, 0, 0, 0, 8];
    let opposing = put(&mut g, Q, TRICKSTER, Zone::Battlefield);
    g.add_counter(opposing, CounterKind::Loyalty, 4);
    reject(&mut g, activate(fink, 0));
    for name in [TRICKSTER, "Oko, Thief of Crowns"] {
        let mut child = g.clone();
        let oko = field(&mut child, name);
        child.add_counter(oko, CounterKind::Loyalty, 4);
        act(&mut child, activate(fink, 0));
        payment(&mut child, [0, 0, 0, 0, 0, 8]);
        child.move_object(oko, Zone::Graveyard);
        settle(&mut child);
        assert_eq!(stats(&child, fink), (10, 10));
        finish_turn(&mut child);
        assert_eq!(stats(&child, fink), (2, 2));
    }
}

#[test]
fn hospitality_search_is_optional_and_only_library_access_shuffles() {
    let mut g = scenario(P);
    let bear = field(&mut g, "Bear Cub");
    let large = field(&mut g, "Fierce Witchstalker");
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.add_counter(bear, CounterKind::PlusOne, 2);
    let grave = put(&mut g, P, TRICKSTER, Zone::Graveyard);
    let wrong = put(&mut g, P, "Oko, Thief of Crowns", Zone::Graveyard);
    let library = put(&mut g, P, TRICKSTER, Zone::Library);
    paid(&mut g, "Oko's Hospitality", [0, 1, 0, 0, 1, 3]);
    pass_pair(&mut g);
    assert_eq!(stats(&g, bear), (5, 5));
    assert_eq!(stats(&g, large), (3, 3));
    assert_eq!(stats(&g, enemy), (2, 2));
    for (search, graveyard, pick) in [
        (false, false, None),
        (true, false, Some(library)),
        (false, true, Some(grave)),
        (true, true, Some(grave)),
    ] {
        let mut child = g.clone();
        let rng = child.state.rng;
        branch(
            &mut child,
            Action::ChooseSearchZones {
                library: search,
                graveyard,
            },
        );
        if search {
            assert!(child.observe(Q).zone_search.unwrap().cards.is_none());
        }
        reject(&mut child, Action::ChooseSearch { card: wrong });
        if let Some(card) = pick {
            branch(&mut child, Action::ChooseSearch { card });
        }
        act(&mut child, Action::FinishSearch);
        settle(&mut child);
        assert_eq!(child.state.rng != rng, search);
        if let Some(id) = pick {
            assert_eq!(child.object_view(id).zone, Zone::Hand);
        }
        finish_turn(&mut child);
        assert_eq!(stats(&child, bear), (4, 4));
        assert_eq!(stats(&child, large), (4, 4));
    }
}

#[test]
fn hydras_last_counter_pays_for_destruction_even_though_the_hydra_dies_before_resolution() {
    let mut g = scenario(P);
    let card = hand(&mut g, "Steelbane Hydra");
    let artifact = field(&mut g, "Swiftfoot Boots");
    let enchantment = put(&mut g, Q, "Improbable Alliance", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card });
    let mut zero = g.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    payment(&mut zero, [0, 0, 0, 0, 2, 0]);
    settle(&mut zero);
    assert_eq!(zero.object_view(card).zone, Zone::Graveyard);
    act(&mut g, Action::ChooseX { value: 2 });
    payment(&mut g, [0, 0, 0, 0, 2, 2]);
    settle(&mut g);
    assert_eq!(stats(&g, card), (2, 2));
    for (recipient, left) in [(artifact, 1), (enchantment, 0)] {
        reject(&mut g, activate(card, 0));
        branch(
            &mut g,
            Action::AnnounceActivate {
                card,
                ability: 0,
                counter_payment: Counters::of(CounterKind::PlusOne, 1),
            },
        );
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
        aim(&mut g, Target::Card(recipient));
        payment(&mut g, [0, 0, 0, 0, 1, 2]);
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), left);
        assert_eq!(g.on_battlefield(card), left != 0);
        assert!(g.on_battlefield(recipient));
        settle(&mut g);
        assert_eq!(g.object_view(recipient).zone, Zone::Graveyard);
    }
}

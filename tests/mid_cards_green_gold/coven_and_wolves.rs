use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

// MID 178,179,186,216
#[test]
fn coven_checks_effective_powers_at_the_time_each_ability_requires() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mentor = enter(&mut g, "Dawnhart Mentor");
    let human = tokens(&g, p, "Human")[0];
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: mentor,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let troupe = put(&mut g, p, "Contortionist Troupe", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: troupe });
    act(&mut g, Action::ChooseX { value: 2 });
    pay(&mut g);
    finish(&mut g);
    assert_eq!(stats(&g, troupe), (2, 2));
    let mut can_pump = g.clone();
    ability_on(&mut can_pump, mentor, 0, &[human]);
    can_pump.move_object(troupe, Zone::Hand);
    finish(&mut can_pump);
    assert_eq!(stats(&can_pump, human), (4, 4));
    assert!(can_pump.keywords(human).contains(Keywords::TRAMPLE));
    step(&mut g, Step::End);
    select(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(human),
        },
    );
    let mut fewer = g.clone();
    fewer.move_object(troupe, Zone::Hand);
    finish(&mut fewer);
    assert_eq!(fewer.counter_count(human, CounterKind::PlusOne), 0);
    finish(&mut g);
    assert_eq!(g.counter_count(human, CounterKind::PlusOne), 1);
    let sentry = put(&mut g, p, "Harvesttide Sentry", Zone::Battlefield);
    let wardens = put(&mut g, p, "Dawnhart Wardens", Zone::Battlefield);
    let small = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let big = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    step(&mut g, Step::BeginCombat);
    finish(&mut g);
    assert_eq!(stats(&g, wardens), (4, 3));
    assert!(g.keywords(wardens).contains(Keywords::VIGILANCE));
    attackers(&mut g, &[sentry]);
    assert!(!g.can_block_pair(small, sentry));
    assert!(g.can_block_pair(big, sentry));
}

// MID 187,-187,188,197
#[test]
fn howl_untaps_a_wolf_and_tamer_and_saryth_grant_their_keywords_to_the_right_permanents() {
    let p = Player::P1;
    let mut g = scenario(p);
    let hound = enter(&mut g, "Hound Tamer");
    let wolf = put(&mut g, p, "Snarling Wolf", Zone::Battlefield);
    let outsider = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.state.objects[wolf as usize].tapped = true;
    cast_card(&mut g, "Howl of the Hunt", Some(Target::Card(wolf)));
    finish(&mut g);
    assert!(!g.object_view(wolf).tapped);
    assert!(g.keywords(wolf).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&g, wolf), (3, 3));
    assert!(!g.keywords(wolf).contains(Keywords::TRAMPLE));
    ability_on(&mut g, hound, 0, &[outsider]);
    finish(&mut g);
    assert_eq!(g.counter_count(outsider, CounterKind::PlusOne), 1);
    g.become_day_night(DayNight::Night);
    assert_eq!(g.object_view(hound).name, "Untamed Pup");
    assert!(g.keywords(wolf).contains(Keywords::TRAMPLE));
    g.state.players[p.index()].mana = [8; 6];
    ability_on(&mut g, hound, 0, &[outsider]);
    finish(&mut g);
    assert_eq!(g.counter_count(outsider, CounterKind::PlusOne), 2);
    let saryth = put(&mut g, p, "Saryth, the Viper's Fang", Zone::Battlefield);
    assert!(g.keywords(wolf).contains(Keywords::HEXPROOF));
    assert!(!g.keywords(saryth).contains(Keywords::HEXPROOF));
    g.state.objects[wolf as usize].tapped = true;
    assert!(g.keywords(wolf).contains(Keywords::DEATHTOUCH));
    ability_on(&mut g, saryth, 0, &[wolf]);
    finish(&mut g);
    assert!(!g.object_view(wolf).tapped);
    assert!(g.object_view(saryth).tapped);
    assert!(!g.keywords(saryth).contains(Keywords::DEATHTOUCH));
}

// MID 190,-190,204,-204
#[test]
fn liberator_sacrifices_and_packleader_creates_wolves_attacking_and_fights_with_another_wolf() {
    let p = Player::P0;
    for night in [false, true] {
        let mut g = scenario(p);
        let liberator = enter(&mut g, "Outland Liberator");
        let huntmaster = enter(&mut g, "Tovolar's Huntmaster");
        let boots = put(&mut g, p.other(), "Swiftfoot Boots", Zone::Battlefield);
        let enchantment = put(&mut g, p, "Howling Moon", Zone::Battlefield);
        assert_eq!(tokens(&g, p, "Wolf").len(), 2);
        if night {
            g.become_day_night(DayNight::Night);
            assert_eq!(g.object_view(liberator).name, "Frenzied Trapbreaker");
            assert_eq!(g.object_view(huntmaster).name, "Tovolar's Packleader");
            attackers(&mut g, &[liberator, huntmaster]);
            select(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(boots),
                },
            );
            finish(&mut g);
            assert_eq!(tokens(&g, p, "Wolf").len(), 4);
            assert_eq!(g.object_view(boots).zone, Zone::Graveyard);
            let foe = put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
            let wolf = tokens(&g, p, "Wolf")[0];
            ability_on(&mut g, huntmaster, 0, &[wolf, foe]);
            finish(&mut g);
            assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
        }
        ability_on(&mut g, liberator, 0, &[enchantment]);
        assert_eq!(g.object_view(liberator).zone, Zone::Graveyard);
        finish(&mut g);
        assert_eq!(g.object_view(enchantment).zone, Zone::Graveyard);
    }
}

// MID 194
#[test]
fn adversary_reflexive_animates_lands_permanently_even_if_the_paid_source_is_removed() {
    let p = Player::P1;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let adversary = cast_card(&mut g, "Primal Adversary", None);
    select(&mut g, Action::ChooseX { value: 2 });
    act(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 2, 2],
        },
    );
    let mut zero = g.clone();
    act(&mut zero, Action::FinishTargets);
    finish(&mut zero);
    assert_eq!(zero.counter_count(adversary, CounterKind::PlusOne), 2);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    act(&mut g, Action::FinishTargets);
    g.move_object(adversary, Zone::Hand);
    finish(&mut g);
    assert!(g.object_view(land).has_subtype("Forest"));
    assert!(g.object_view(land).has_subtype("Wolf"));
    assert!(g.keywords(land).contains(Keywords::HASTE));
    g.finish_cleanup();
    assert_eq!(stats(&g, land), (3, 3));
}

use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
#[test]
fn crushing_canopy_and_sawblade_slinger_resolve_their_selected_modes_against_legal_opposing_permanents()
 {
    let p = Player::P0;
    let mut base = scenario(p);
    let enchantment = put(&mut base, p.other(), "Howling Moon", Zone::Battlefield);
    let flyer = put(&mut base, p.other(), "Serra Angel", Zone::Battlefield);
    let zombie = put(&mut base, p.other(), "Diregraf Ghoul", Zone::Battlefield);
    let artifact = put(&mut base, p.other(), "Swiftfoot Boots", Zone::Battlefield);
    for (mode, target) in [(0, flyer), (1, enchantment)] {
        let mut g = base.clone();
        let canopy = put(&mut g, p, "Crushing Canopy", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: canopy });
        act(&mut g, Action::ChooseMode { mode });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(zombie),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if_legal(&mut g, Action::FinishTargets);
        pay(&mut g);
        finish(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Graveyard);
    }
    for (mode, target) in [(0, None), (1, Some(artifact)), (2, Some(zombie))] {
        let mut g = base.clone();
        let slinger = cast_card(&mut g, "Sawblade Slinger", None);
        select(&mut g, Action::ChooseMode { mode });
        if let Some(id) = target {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
        }
        finish(&mut g);
        assert_eq!(
            g.object_view(artifact).zone,
            if mode == 1 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(
            g.object_view(zombie).zone,
            if mode == 2 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        if mode == 2 {
            assert_eq!(g.object_view(slinger).damage, 2);
        }
    }
    let mut g = base;
    let kindred = put(&mut g, p.other(), "Firdoch Core", Zone::Battlefield);
    let slinger = cast_card(&mut g, "Sawblade Slinger", None);
    select(&mut g, Action::ChooseMode { mode: 2 });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(kindred),
        },
    );
    if_legal(&mut g, Action::FinishTargets);
    let mut animated = g.clone();
    finish(&mut g);
    assert_eq!(g.object_view(slinger).damage, 0);
    assert_eq!(g.object_view(kindred).zone, Zone::Battlefield);
    if animated.actor() != Some(p.other()) {
        act(&mut animated, Action::Pass);
    }
    activate(&mut animated, kindred, 1);
    finish(&mut animated);
    assert_eq!(animated.object_view(slinger).zone, Zone::Graveyard);
    assert_eq!(animated.object_view(kindred).zone, Zone::Graveyard);
}
#[test]
fn glorious_sunrise_can_choose_its_four_combat_effects_and_samples_power_on_resolution() {
    let p = Player::P1;
    let mut base = scenario(p);
    enter(&mut base, "Glorious Sunrise");
    let bear = put(&mut base, p, "Bear Cub", Zone::Battlefield);
    let land = put(&mut base, p.other(), "Mountain", Zone::Battlefield);
    for mode in 0..4 {
        let mut g = base.clone();
        let hand = g.state.players[p.index()].library.len();
        step(&mut g, Step::BeginCombat);
        select(&mut g, Action::ChooseMode { mode });
        if mode == 1 {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(land),
                },
            );
        }
        if mode == 2 {
            let mut b = g.clone();
            finish(&mut b);
            assert_eq!(b.state.players[p.index()].library.len(), hand);
            g.add_counter(bear, CounterKind::PlusOne, 1);
        }
        finish(&mut g);
        match mode {
            0 => {
                assert_eq!(stats(&g, bear), (3, 3));
                assert!(g.keywords(bear).contains(Keywords::TRAMPLE));
            }
            1 => {
                let grant = g.observe(p).self_granted_abilities.unwrap()[0];
                act(&mut g, Action::Pass);
                let action = Action::AnnounceSelfGrantedMana {
                    source: g.object_ref(land),
                    grant_timestamp: grant.timestamp,
                    counter_payment: Counters::default(),
                    production: [0, 0, 0, 0, 3, 0],
                };
                let before = g.state.players[p.other().index()].mana[4];
                act(&mut g, action);
                if g.state.announcing.is_some() {
                    pay(&mut g);
                }
                assert_eq!(g.state.players[p.other().index()].mana[4], before + 3);
            }
            2 => assert_eq!(g.state.players[p.index()].library.len(), hand - 1),
            _ => assert_eq!(g.state.players[p.index()].life, 23),
        }
    }
}
#[test]
fn retrieve_returns_both_legal_graveyard_groups_and_exiles_its_own_resolving_spell() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let land = put(&mut g, p, "Forest", Zone::Graveyard);
    let shock = put(&mut g, p, "Shock", Zone::Graveyard);
    let retrieve = put(&mut g, p, "Retrieve", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: retrieve });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(shock),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    if_legal(&mut g, Action::FinishTargets);
    pay(&mut g);
    finish(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Hand);
    assert_eq!(g.object_view(land).zone, Zone::Hand);
    assert_eq!(g.object_view(retrieve).zone, Zone::Exile);
}
#[test]
fn dorothea_sacrifices_itself_and_its_disturbed_aura_creates_a_separate_temporary_attacker() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spirit = enter(&mut g, "Dorothea, Vengeful Victim");
    assert!(g.keywords(spirit).contains(Keywords::FLYING));
    attackers(&mut g, &[spirit]);
    finish(&mut g);
    g.state.step = Step::CombatDamage;
    resolve_one(&mut g);
    finish(&mut g);
    assert_eq!(g.object_view(spirit).zone, Zone::Graveyard);
    g.begin_step(Step::Main2);
    g.state.players[p.index()].mana = [1, 1, 0, 0, 0, 1];
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let disturb = Action::AnnounceDisturb {
        object: g.object_ref(spirit),
        flash_surcharge: false,
    };
    act(&mut g, disturb);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    pay(&mut g);
    finish(&mut g);
    assert_eq!(
        g.object_view(spirit).card,
        Card::from_name("Dorothea's Retribution").unwrap()
    );
    attackers(&mut g, &[bear]);
    finish(&mut g);
    let t = tokens(&g, p, "Spirit")[0];
    assert!(g.object_view(t).tapped && g.keywords(t).contains(Keywords::FLYING));
    assert!(g.state.attackers.iter().any(|a| a.card == t));
    assert_eq!(stats(&g, t), (4, 4));
    g.state.step = Step::CombatDamage;
    resolve_one(&mut g);
    finish(&mut g);
    assert!(!g.on_battlefield(t));
    assert!(g.on_battlefield(bear));
}
#[test]
fn edgar_returns_as_his_coffin_and_restores_his_vampire_anthem_after_three_upkeeps() {
    let p = Player::P1;
    let mut g = scenario(p);
    let vampire = put(&mut g, p, "Bloodtithe Harvester", Zone::Battlefield);
    let edgar = enter(&mut g, "Edgar, Charmed Groom");
    assert_eq!(stats(&g, edgar), (4, 4));
    assert_eq!(stats(&g, vampire), (4, 3));
    cast_card(&mut g, "Murder", Some(Target::Card(edgar)));
    finish(&mut g);
    assert_eq!(
        g.object_view(edgar).card,
        Card::from_name("Edgar Markov's Coffin").unwrap()
    );
    assert_eq!(stats(&g, vampire), (3, 2));
    for n in 1..=3 {
        step(&mut g, Step::Upkeep);
        finish(&mut g);
        assert_eq!(tokens(&g, p, "Vampire").len(), n);
        assert_eq!(
            g.counter_count(edgar, CounterKind::Bloodline),
            if n == 3 { 0 } else { n as u64 }
        );
    }
    assert_eq!(
        g.object_view(edgar).card,
        Card::from_name("Edgar, Charmed Groom").unwrap()
    );
    let token = tokens(&g, p, "Vampire")[0];
    assert!(g.keywords(token).contains(Keywords::LIFELINK));
    assert_eq!(stats(&g, token), (2, 2));
}
#[test]
fn kaya_grants_deathtouch_to_creatures_doubles_later_token_creation_and_counts_both_graveyards() {
    let p = Player::P0;
    let mut base = scenario(p);
    let recruit = enter(&mut base, "Rural Recruit");
    let boar = tokens(&base, p, "Boar")[0];
    let kaya = enter(&mut base, "Kaya, Geist Hunter");
    assert_eq!(base.counter_count(kaya, CounterKind::Loyalty), 3);
    let mut plus = base.clone();
    ability_on(&mut plus, kaya, 0, &[boar]);
    finish(&mut plus);
    for id in [recruit, boar] {
        assert!(plus.keywords(id).contains(Keywords::DEATHTOUCH));
    }
    assert_eq!(plus.counter_count(boar, CounterKind::PlusOne), 1);
    let mut double = base.clone();
    activate(&mut double, kaya, 1);
    finish(&mut double);
    double.move_object(kaya, Zone::Exile);
    enter(&mut double, "Rural Recruit");
    assert_eq!(tokens(&double, p, "Boar").len(), 3);
    let mut ult = base;
    ult.set_counters(kaya, Counters::of(CounterKind::Loyalty, 7));
    let a = put(&mut ult, p, "Forest", Zone::Graveyard);
    let b = put(&mut ult, p.other(), "Shock", Zone::Graveyard);
    activate(&mut ult, kaya, 2);
    finish(&mut ult);
    assert_eq!(ult.object_view(a).zone, Zone::Exile);
    assert_eq!(ult.object_view(b).zone, Zone::Exile);
    let spirits = tokens(&ult, p, "Spirit");
    assert_eq!(spirits.len(), 2);
    assert!(
        spirits
            .into_iter()
            .all(|id| stats(&ult, id) == (1, 1) && ult.keywords(id).contains(Keywords::FLYING))
    );
}

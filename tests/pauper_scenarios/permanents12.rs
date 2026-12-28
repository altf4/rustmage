//! Aura grants, delayed searches, conditional global bonuses and upkeep payments.
use super::permanents::{activate, granted, play, pool, produce};
use crate::flows::{
    advance, announce_activation, apply_raw_and_index, attack, checkpoint, start_step,
};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn infectious_bloodlust_requires_attack_and_searches_for_its_own_name() {
    let mut g = scenario(P);
    let name = "Infectious Bloodlust";
    let unit = play(&mut g, "Bear Cub", None);
    let next = put(&mut g, P, name, Zone::Library);
    let other = put(&mut g, P, "Holy Strength", Zone::Library);
    let aura = play(&mut g, name, Some(Target::Card(unit)));
    assert_eq!(stats(&g, unit), (4, 3));
    assert!(g.keywords(unit).contains(Keywords::HASTE));
    assert!(g.attacks_each_combat(unit));
    let mut attack_turn = g.clone();
    advance(&mut attack_turn, |g| g.state.pending == Pending::Attackers);
    reject(&mut attack_turn, Action::FinishAttackers);
    act(&mut attack_turn, Action::Attack { card: unit });
    g.move_object(unit, Zone::Graveyard);
    g.state_based_actions();
    g.prepare_triggers();
    checkpoint(&mut g, Action::ChooseOptional { accept: false });
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(next).zone, Zone::Library);
    act(&mut g, Action::ChooseOptional { accept: true });
    reject(&mut g, Action::ChooseSearch { card: other });
    apply_raw_and_index(&mut g, Action::ChooseSearch { card: next });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert!(g.observe(Q).known_hand.contains(&g.object_ref(next)));
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
}

#[test]
fn a_vehicle_attack_exiles_the_creature_caught_in_the_brights() {
    let mut g = scenario(P);
    let victim = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let pilot = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let vehicle = put(&mut g, P, "Dragonfly Suit", Zone::Battlefield);
    let aura = play(&mut g, "Caught in the Brights", Some(Target::Card(victim)));
    assert!(!g.can_declare_attacker(Q, victim));
    assert!(!g.can_block_pair(victim, pilot));
    let mut ordinary = g.clone();
    attack(&mut ordinary, pilot);
    settle(&mut ordinary);
    assert!(ordinary.on_battlefield(victim));
    announce_activation(&mut g, vehicle, 0);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    let object = g.object_ref(pilot);
    act(&mut g, Action::ChooseCrewer { object });
    act(&mut g, Action::FinishCrew);
    settle(&mut g);
    attack(&mut g, vehicle);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
}

#[test]
fn the_whip_grants_its_bearers_controller_a_trigger_only_for_a_solo_attack() {
    for (player, alone) in [(P, true), (P, false), (Q, true)] {
        let mut g = scenario(P);
        let bearer = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let buddy = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let equipment = play(&mut g, "Voltaic Whip", None);
        activate(&mut g, equipment, 0, Some(Target::Card(bearer)));
        assert_eq!(stats(&g, bearer), (4, 2));
        if player == Q {
            g.change_controller(g.object_ref(bearer), Q);
            g.state.active = Q;
            g.state.priority = Q;
            g.state.objects[bearer as usize].summoning_sick = false;
        }
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        act(&mut g, Action::Attack { card: bearer });
        if !alone {
            act(&mut g, Action::Attack { card: buddy });
        }
        act(&mut g, Action::FinishAttackers);
        settle(&mut g);
        assert_eq!(
            g.state.players[player.index()].cards_drawn_this_turn,
            u64::from(alone)
        );
        assert_eq!(g.state.players[player.index()].life, 20 - i128::from(alone));
        assert_eq!(g.state.players[player.other().index()].life, 20);
    }
}

#[test]
fn gaea_accepts_only_basic_forests_once_at_sorcery_speed_and_can_fund_green() {
    let mut g = scenario(P);
    let source = play(&mut g, "Gaea's Touch", None);
    let forest = put(&mut g, P, "Snow-Covered Forest", Zone::Hand);
    let wrong = put(&mut g, P, "Island", Zone::Hand);
    let nonbasic = put(&mut g, P, "Temple Garden", Zone::Hand);
    let start = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    let mut off = g.clone();
    off.state.step = Step::End;
    reject(&mut off, start.clone());
    apply_raw_and_index(&mut g, start.clone());
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    checkpoint(&mut g, Action::DeclineHandEntry);
    assert!(g.observe(Q).effect_choice.is_none());
    for id in [wrong, nonbasic] {
        let object = g.object_ref(id);
        reject(&mut g, Action::PutHandPermanent { object });
    }
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineHandEntry);
    settle(&mut decline);
    reject(&mut decline, start.clone());
    let object = g.object_ref(forest);
    apply_raw_and_index(&mut g, Action::PutHandPermanent { object });
    settle(&mut g);
    assert!(g.on_battlefield(forest));
    assert!(!g.object_view(forest).tapped);
    reject(&mut g, start);
    g.state.players[0].mana = [0; 6];
    produce(&mut g, source, pool("GG"));
    assert_eq!(g.state.players[0].mana, pool("GG"));
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
}

#[test]
fn the_skill_grants_a_second_tap_activation_only_to_a_wizard() {
    for (name, wizard) in [("Bear Cub", false), ("Changeling Outcast", true)] {
        let mut g = scenario(P);
        let bearer = put(&mut g, P, name, Zone::Battlefield);
        let target = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let skill = play(&mut g, "Lavamancer's Skill", Some(Target::Card(bearer)));
        let grantor = g.object_ref(skill);
        let second = Action::AnnounceAttachedAbility {
            grantor,
            ability: 1,
        };
        if !wizard {
            reject(&mut g, second.clone());
        }
        let mut first = g.clone();
        granted(&mut first, skill, 0, Some(Target::Card(target)));
        assert_eq!(first.object_view(target).damage, 1);
        assert!(first.object_view(bearer).tapped);
        if wizard {
            granted(&mut g, skill, 1, Some(Target::Card(target)));
            assert_eq!(g.object_view(target).damage, 2);
            assert!(g.object_view(bearer).tapped);
            reject(&mut g, second);
        }
    }
}

#[test]
fn fencers_magemark_checks_creature_control_and_ignores_aura_control() {
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let mark = play(&mut g, "Fencer's Magemark", Some(Target::Card(unit)));
    assert_eq!(stats(&g, unit), (3, 3));
    assert!(g.keywords(unit).contains(Keywords::FIRST_STRIKE));
    assert_eq!(stats(&g, ally), (2, 2));
    let second = play(&mut g, "Flight", Some(Target::Card(ally)));
    g.change_controller(g.object_ref(second), Q);
    play(&mut g, "Flight", Some(Target::Card(enemy)));
    assert_eq!(stats(&g, ally), (3, 3));
    assert!(g.keywords(ally).contains(Keywords::FIRST_STRIKE));
    assert_eq!(stats(&g, enemy), (2, 2));
    g.change_controller(g.object_ref(mark), Q);
    assert_eq!(stats(&g, ally), (2, 2));
    assert!(!g.keywords(ally).contains(Keywords::FIRST_STRIKE));
    assert_eq!(stats(&g, enemy), (3, 3));
    assert!(g.keywords(enemy).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn upkeep_payments_retain_sunken_city_and_aura_flux_checks_each_other_enchantment() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Wind Drake", Zone::Battlefield);
    let other = put(&mut g, Q, "Wind Drake", Zone::Battlefield);
    let red = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let city = play(&mut g, "Sunken City", None);
    assert_eq!(stats(&g, own), (3, 3));
    assert_eq!(stats(&g, other), (3, 3));
    assert_eq!(stats(&g, red), (3, 3));
    start_step(&mut g, Step::Upkeep);
    g.state.players[0].mana = pool("UU");
    checkpoint(&mut g, Action::DeclineResolutionMana);
    let mut keep = g.clone();
    act(
        &mut keep,
        Action::PayResolutionMana {
            payment: pool("UU"),
        },
    );
    settle(&mut keep);
    assert!(keep.on_battlefield(city));
    act(&mut g, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(g.object_view(city).zone, Zone::Graveyard);
    assert_eq!(stats(&g, own), (2, 2));
    assert_eq!(stats(&g, other), (2, 2));
    for controller in [P, Q] {
        let mut g = scenario(controller);
        let flux = put(&mut g, P, "Aura Flux", Zone::Battlefield);
        let owes = put(&mut g, controller, "Impact Tremors", Zone::Battlefield);
        let safe = put(
            &mut g,
            controller.other(),
            "Impact Tremors",
            Zone::Battlefield,
        );
        start_step(&mut g, Step::Upkeep);
        g.state.players[controller.index()].mana = pool("GG");
        checkpoint(&mut g, Action::DeclineResolutionMana);
        assert_eq!(g.actor(), Some(controller));
        let mut keep = g.clone();
        act(
            &mut keep,
            Action::PayResolutionMana {
                payment: pool("GG"),
            },
        );
        settle(&mut keep);
        assert!(keep.on_battlefield(owes));
        act(&mut g, Action::DeclineResolutionMana);
        settle(&mut g);
        assert_eq!(g.object_view(owes).zone, Zone::Graveyard);
        assert!(g.on_battlefield(flux));
        assert!(g.on_battlefield(safe));
    }
}

#[test]
fn goblin_shrine_checks_the_enchanted_land_but_its_departure_always_hits_goblins() {
    for (land, boost) in [("Mountain", 1), ("Stomping Ground", 0), ("Island", 0)] {
        let mut g = scenario(P);
        let own = put(&mut g, P, "Goblin Raider", Zone::Battlefield);
        let enemy = put(&mut g, Q, "Goblin Raider", Zone::Battlefield);
        let ordinary = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let recipient = put(&mut g, Q, land, Zone::Battlefield);
        let shrine = play(&mut g, "Goblin Shrine", Some(Target::Card(recipient)));
        for goblin in [own, enemy] {
            assert_eq!(stats(&g, goblin), (2 + boost, 2), "{land}");
        }
        assert_eq!(stats(&g, ordinary), (2, 2));
        g.move_object(shrine, Zone::Hand);
        g.prepare_triggers();
        settle(&mut g);
        for goblin in [own, enemy] {
            assert_eq!(stats(&g, goblin), (2, 2));
            assert_eq!(g.object_view(goblin).damage, 1);
        }
        assert_eq!(g.object_view(ordinary).damage, 0);
    }
}

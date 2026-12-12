use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn declare(g: &mut Game, attackers: &[CardId]) {
    g.begin_step(Step::BeginCombat);
    act(g, Action::Pass);
    act(g, Action::Pass);
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}
fn resolve(g: &mut Game) {
    for _ in 0..20 {
        if g.state.stack.is_empty()
            && g.state.pending_triggers.is_empty()
            && g.state.pending == Pending::Priority
        {
            return;
        }
        choose(g, |a| matches!(a, Action::Pass | Action::PutTrigger { .. }));
    }
    panic!("unresolved combat trigger");
}
fn damage(g: &mut Game, src: CardId, victim: Player, amount: i128) {
    g.apply_damage_batch(&[DamageEvent {
        source: g.damage_source(src),
        target: Target::Player(victim),
        amount,
        combat: true,
        preventable: true,
    }]);
    g.prepare_triggers();
}
fn tokens(g: &Game, p: Player, token: Card) -> usize {
    g.state
        .objects
        .iter()
        .filter(|o| o.card == token && o.controller == p && o.zone == Zone::Battlefield)
        .count()
}

#[test]
fn asari_raiiyu_and_isshin_pay_off_one_samurai_attacking_alone() {
    let p = Player::P1;
    let mut g = scenario(p);
    let captain = put(&mut g, p, "Asari Captain", Zone::Battlefield);
    let raiyuu = put(&mut g, p, "Raiyuu, Storm's Edge", Zone::Battlefield);
    put(&mut g, p, "Isshin, Two Heavens as One", Zone::Battlefield);
    let mut together = g.clone();
    declare(&mut together, &[raiyuu, captain]);
    resolve(&mut together);
    assert_eq!(stats(&together, raiyuu), (3, 3));
    assert_eq!(together.observe(p).additional_combats, 0);
    declare(&mut g, &[raiyuu]);
    resolve(&mut g);
    assert_eq!(stats(&g, raiyuu), (9, 3));
    assert!(!g.object_view(raiyuu).tapped);
    assert_eq!(g.observe(p).additional_combats, 2);
}

#[test]
fn risona_checks_the_counter_on_both_sides_of_the_combat_damage_event() {
    let p = Player::P0;
    let mut g = scenario(p);
    let risona = put(&mut g, p, "Risona, Asari Commander", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    damage(&mut g, risona, p.other(), 3);
    resolve(&mut g);
    assert_eq!(g.counter_count(risona, CounterKind::Indestructible), 1);
    damage(&mut g, risona, p.other(), 3);
    resolve(&mut g);
    assert_eq!(g.counter_count(risona, CounterKind::Indestructible), 1);
    damage(&mut g, foe, p, 2);
    resolve(&mut g);
    assert_eq!(g.counter_count(risona, CounterKind::Indestructible), 0);
}

#[test]
fn naomi_needs_both_permanent_types_on_entry_and_her_attack_trigger_checks_again() {
    let p = Player::P1;
    let mut g = scenario(p);
    let equipment = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    let enchantment = put(&mut g, p, "Roaring Earth", Zone::Battlefield);
    let source = put(&mut g, p, "Naomi, Pillar of Order", Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    assert_eq!(tokens(&g, p, Card(7493)), 1);
    g.state.objects[source as usize].summoning_sick = false;
    declare(&mut g, &[source]);
    g.move_object(equipment, Zone::Graveyard);
    resolve(&mut g);
    assert_eq!(tokens(&g, p, Card(7493)), 1);
    assert_eq!(g.object_view(enchantment).zone, Zone::Battlefield);
}

#[test]
fn spring_leaf_recovers_a_permanent_and_kappa_only_exiles_the_damaged_players_permanent() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Spring-Leaf Avenger", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Graveyard);
    let instant = put(&mut g, p, "Shock", Zone::Graveyard);
    damage(&mut g, source, p.other(), 6);
    let target = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    reject(&mut g, target(instant));
    act(&mut g, target(land));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Hand);
    let kappa = put(&mut g, p, "Kappa Tech-Wrecker", Zone::Hand);
    cast(&mut g, kappa, None);
    settle(&mut g);
    assert_eq!(g.counter_count(kappa, CounterKind::Deathtouch), 1);
    let opponent = put(&mut g, p.other(), "Oni-Cult Anvil", Zone::Battlefield);
    let mine = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    damage(&mut g, kappa, p.other(), 1);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::ChooseOptional { accept: true });
    reject(&mut g, target(mine));
    act(&mut g, target(opponent));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    settle(&mut g);
    assert_eq!(g.counter_count(kappa, CounterKind::Deathtouch), 0);
    assert_eq!(g.object_view(opponent).zone, Zone::Exile);
}

#[test]
fn the_anvil_can_sacrifice_itself_and_its_once_each_turn_trigger_survives_the_cost() {
    let p = Player::P1;
    let mut g = scenario(p);
    let anvil = put(&mut g, p, "Oni-Cult Anvil", Zone::Battlefield);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: anvil,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let object = g.object_ref(anvil);
    act(&mut g, Action::ChooseAdditionalCost { object });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    resolve(&mut g);
    assert_eq!(g.object_view(anvil).zone, Zone::Graveyard);
    assert_eq!(tokens(&g, p, Card(7505)), 1);
    assert_eq!(
        (
            g.state.players[p.index()].life,
            g.state.players[p.other().index()].life
        ),
        (21, 19)
    );
}

#[test]
fn hinata_charges_the_opponent_for_each_target_and_reduces_its_controllers_spell() {
    for own in [true, false] {
        let p = Player::P0;
        let mut g = scenario(p);
        put(
            &mut g,
            if own { p } else { p.other() },
            "Hinata, Dawn-Crowned",
            Zone::Battlefield,
        );
        let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let rebuke = put(&mut g, p, "Boon of Boseiju", Zone::Hand);
        g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
        if !own {
            reject(&mut g, Action::AnnounceCast { card: rebuke });
            g.state.players[p.index()].mana[5] = 2;
        }
        cast(&mut g, rebuke, Some(Target::Card(bear)));
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    }
}

//! Emissary triggers and activations belong to the enchantment's controller.
use crate::{
    forks::{aim, branch},
    passes,
    support::*,
    ths_auras_bestow_cards::bestow,
};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn attack(g: &mut Game, active: Player, action: Action) {
    g.state.active = active;
    g.state.priority = active;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(g, action);
    act(g, Action::FinishAttackers);
}

#[test]
fn heliods_emissary_taps_only_its_controllers_enemies_on_either_attack() {
    for bestowed in [false, true] {
        let mut g = scenario(P);
        let friend = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let (active, attacker, source) = if bestowed {
            let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
            let card = put(&mut g, P, "Heliod's Emissary", Zone::Hand);
            bestow(&mut g, card, host);
            settle(&mut g);
            (Q, host, card)
        } else {
            let card = put(&mut g, P, "Heliod's Emissary", Zone::Battlefield);
            (P, card, card)
        };
        attack(&mut g, active, Action::Attack { card: attacker });
        assert_eq!(g.actor(), Some(P));
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(friend),
            },
        );
        aim(&mut g, Target::Card(foe));
        assert_eq!(g.state.stack.len(), 1);
        assert_eq!(g.state.stack[0].controller, P);
        assert!(!g.object_view(foe).tapped);
        let mut stale = g.clone();
        stale.change_controller(stale.object_ref(foe), P);
        settle(&mut stale);
        assert!(!stale.object_view(foe).tapped);

        g.move_object(source, Zone::Graveyard);
        settle(&mut g);
        assert!(g.object_view(foe).tapped);
        assert!(!g.object_view(friend).tapped);
    }
}

#[test]
fn thassas_emissary_draws_on_player_hits_and_twice_for_a_foreign_double_striker() {
    let mut own = scenario(P);
    let crab = put(&mut own, P, "Thassa's Emissary", Zone::Battlefield);
    let blocker = put(&mut own, Q, "Bear Cub", Zone::Battlefield);
    attack(&mut own, P, Action::Attack { card: crab });
    passes(&mut own);
    let mut blocked = own.clone();
    act(
        &mut blocked,
        Action::Block {
            attacker: crab,
            blocker,
        },
    );
    act(&mut blocked, Action::FinishBlockers);
    passes(&mut blocked);
    settle(&mut blocked);
    assert_eq!(blocked.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(blocked.state.players[0].cards_drawn_this_turn, 0);
    act(&mut own, Action::FinishBlockers);
    passes(&mut own);
    settle(&mut own);
    assert_eq!(own.state.players[1].life, 17);
    assert_eq!(own.state.players[0].cards_drawn_this_turn, 1);

    let mut g = scenario(P);
    let ace = put(&mut g, Q, "Fencing Ace", Zone::Battlefield);
    let aura = put(&mut g, P, "Thassa's Emissary", Zone::Hand);
    bestow(&mut g, aura, ace);
    settle(&mut g);
    let mut walker = g.clone();
    let liliana = put(&mut walker, P, "Liliana of the Veil", Zone::Battlefield);
    walker.add_counter(liliana, CounterKind::Loyalty, 10);
    let defender = walker.object_ref(liliana);
    attack(
        &mut walker,
        Q,
        Action::AttackPlaneswalker {
            card: ace,
            defender,
        },
    );
    crate::flows::advance(&mut walker, |s| s.state.step == Step::Main2);
    assert_eq!(walker.counter_count(liliana, CounterKind::Loyalty), 2);
    assert_eq!(walker.state.players[0].cards_drawn_this_turn, 0);

    let mut noncombat = g.clone();
    noncombat.apply_damage_batch(&[DamageEvent {
        source: noncombat.damage_source(ace),
        target: Target::Player(P),
        combat: false,
        amount: 1,
        preventable: true,
    }]);
    noncombat.advance_replacements(true);
    noncombat.prepare_triggers();
    settle(&mut noncombat);
    assert_eq!(noncombat.state.players[0].life, 19);
    assert_eq!(noncombat.state.players[0].cards_drawn_this_turn, 0);

    attack(&mut g, Q, Action::Attack { card: ace });
    passes(&mut g);
    act(&mut g, Action::FinishBlockers);
    for (step, hits) in [(Step::FirstStrikeDamage, 1), (Step::CombatDamage, 2)] {
        passes(&mut g);
        assert_eq!(g.state.step, step);
        assert_eq!(g.state.stack.len(), 1);
        assert_eq!(g.state.stack[0].controller, P);
        assert_eq!(g.state.players[0].life, 20 - 4 * hits);
        settle(&mut g);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, hits as u64);
        assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
    }
}

fn activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn discard_to_pump(g: &mut Game, source: CardId, fodder: CardId, land: CardId) {
    branch(g, activation(source));
    assert_eq!(g.actor(), Some(P));
    let bad = g.object_ref(land);
    reject(g, Action::ChooseAdditionalCost { object: bad });
    let object = g.object_ref(fodder);
    assert!(!g.observe(Q).known_hand.contains(&object));
    branch(g, Action::ChooseAdditionalCost { object });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    assert_eq!(g.object_view(fodder).zone, Zone::Graveyard);
    assert_eq!(g.state.stack.len(), 1);
}

#[test]
fn erebos_emissary_uses_its_form_at_resolution_and_only_its_controller_can_discard() {
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let snake = put(&mut g, P, "Erebos's Emissary", Zone::Hand);
    bestow(&mut g, snake, host);
    settle(&mut g);
    g.state.players[0].mana = [0; 6];
    let land = put(&mut g, P, "Forest", Zone::Hand);
    put(&mut g, Q, "Hill Giant", Zone::Hand);
    reject(&mut g, activation(snake));
    let mut opponent = g.clone();
    act(&mut opponent, Action::Pass);
    reject(&mut opponent, activation(snake));
    reject(&mut opponent, activation(host));

    let fodder = put(&mut g, P, "Grizzly Bears", Zone::Hand);
    discard_to_pump(&mut g, snake, fodder, land);
    assert_eq!(stats(&g, host), (5, 5));
    let mut early = g.clone();
    early.move_object(host, Zone::Hand);
    early.state_based_actions();
    settle(&mut early);
    assert_eq!(stats(&early, snake), (5, 5));
    let second = put(&mut early, P, "Hill Giant", Zone::Hand);
    discard_to_pump(&mut early, snake, second, land);
    settle(&mut early);
    assert_eq!(stats(&early, snake), (7, 7));
    early.begin_step(Step::Cleanup);
    early.finish_cleanup();
    assert_eq!(stats(&early, snake), (3, 3));

    let mut departed = g.clone();
    departed.move_object(snake, Zone::Exile);
    settle(&mut departed);
    assert_eq!(stats(&departed, host), (4, 4));
    departed.finish_cleanup();
    assert_eq!(stats(&departed, host), (2, 2));

    settle(&mut g);
    assert_eq!(stats(&g, host), (7, 7));
    g.move_object(host, Zone::Exile);
    g.state_based_actions();
    assert_eq!(stats(&g, snake), (3, 3));
}

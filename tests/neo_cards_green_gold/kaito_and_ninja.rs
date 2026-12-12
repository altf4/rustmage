use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn stalker_ignores_nonplus_counters_and_rechecks_its_recipient() {
    let p = Player::P0;
    let mut game = scenario(p);
    let stalker = put(&mut game, p, "Coiling Stalker", Zone::Battlefield);
    let shield = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let plus = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    game.add_counter(shield, CounterKind::Shield, 1);
    game.add_counter(plus, CounterKind::PlusOne, 1);
    let hit = DamageEvent {
        preventable: true,
        source: game.damage_source(stalker),
        target: Target::Player(p.other()),
        amount: 2,
        combat: true,
    };
    game.apply_damage_batch(&[hit]);
    game.prepare_triggers();
    let target = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    reject(&mut game, target(plus));
    reject(&mut game, target(other));
    act(&mut game, target(shield));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let checkpoint = game.snapshot();
    game.add_counter(shield, CounterKind::PlusOne, 1);
    settle(&mut game);
    assert_eq!(game.counter_count(shield, CounterKind::PlusOne), 1);
    game.restore(&checkpoint).unwrap();
    settle(&mut game);
    assert_eq!(game.counter_count(shield, CounterKind::PlusOne), 1);
}

#[test]
fn kaito_makes_a_ninja_and_phases_out_at_the_end_of_his_entry_turn() {
    let p = Player::P1;
    let mut game = scenario(p);
    let walker = put(&mut game, p, "Kaito Shizuki", Zone::Hand);
    cast(&mut game, walker, None);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: walker,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(
        game.state
            .objects
            .iter()
            .any(|o| o.card == Card(7494) && o.controller == p && o.zone == Zone::Battlefield)
    );
    game.state.step = Step::Main2;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::PhasedOut);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
}

fn loyalty(g: &mut Game, walker: CardId, ability: u16) {
    act(
        g,
        Action::AnnounceActivate {
            card: walker,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
#[test]
fn kaito_draws_then_discards_only_before_an_attack_and_the_emblem_recruits_blue_or_black_creatures()
{
    let p = Player::P0;
    let mut base = scenario(p);
    let walker = put(&mut base, p, "Kaito Shizuki", Zone::Battlefield);
    base.set_counters(walker, Counters::of(CounterKind::Loyalty, 7));
    let bearer = put(&mut base, p, "Bear Cub", Zone::Battlefield);
    let unwanted = put(&mut base, p, "Mountain", Zone::Hand);
    let drawn = put(&mut base, p, "Island", Zone::Library);
    for attacked in [true, false] {
        let mut g = base.clone();
        if attacked {
            g.begin_step(Step::BeginCombat);
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            act(&mut g, Action::Attack { card: bearer });
            act(&mut g, Action::FinishAttackers);
            g.begin_step(Step::Main2);
        }
        loyalty(&mut g, walker, 0);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert_eq!(g.object_view(drawn).zone, Zone::Hand);
        if !attacked {
            act(&mut g, Action::Discard { card: unwanted });
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(unwanted).zone,
            if attacked {
                Zone::Hand
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 8);
    }
    let mut g = base;
    let blue = put(&mut g, p, "Enduring Curiosity", Zone::Library);
    let black = put(&mut g, p, "Virus Beetle", Zone::Library);
    let green = put(&mut g, p, "Grizzly Bears", Zone::Library);
    loyalty(&mut g, walker, 2);
    settle(&mut g);
    assert!(
        g.state
            .objects
            .iter()
            .any(|o| o.zone == Zone::Command && o.card == Card(7507) && o.controller == p)
    );
    g.apply_damage_batch(&[DamageEvent {
        source: g.damage_source(bearer),
        target: Target::Player(p.other()),
        amount: 2,
        preventable: true,
        combat: true,
    }]);
    g.prepare_triggers();
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(
        g.legal_actions()
            .contains(&Action::ChooseSearch { card: blue })
    );
    assert!(
        g.legal_actions()
            .contains(&Action::ChooseSearch { card: black })
    );
    reject(&mut g, Action::ChooseSearch { card: green });
    act(&mut g, Action::ChooseSearch { card: black });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_eq!(g.object_view(black).zone, Zone::Battlefield);
    assert!(!g.object_view(black).tapped);
}

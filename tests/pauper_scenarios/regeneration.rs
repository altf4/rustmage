//! Additional costs for effects that bypass regeneration.
use crate::flows::{apply_raw_and_index, choose_targets};
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn setup() -> (fixture_rules::Guard, Game, CardId, CardId) {
    const SHIELD: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            &[Instruction::Regenerate(Subject::Targets)],
        ),
        ..CardRules::EMPTY
    };
    let rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &SHIELD)]);
    let mut g = scenario(P);
    let target = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let card = put(&mut g, P, "Opt", Zone::Hand);
    cast(&mut g, card, Some(Target::Card(target)));
    settle(&mut g);
    assert_eq!(
        g.observe(Q).regeneration_shields[0].recipient,
        g.object_ref(target)
    );
    (rules, g, target, card)
}

fn material(g: &Game, id: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: g.object_ref(id),
    }
}

#[test]
fn zombie_assassin_exiles_two_cards_and_its_source_as_cost() {
    let (_rules, mut g, target, first) = setup();
    let card = put(&mut g, P, "Zombie Assassin", Zone::Battlefield);
    let wrong = put(&mut g, Q, "Mountain", Zone::Graveyard);
    let start = Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    reject(&mut g, start.clone());
    let second = put(&mut g, P, "Shock", Zone::Graveyard);
    apply_raw_and_index(&mut g, start);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
    choose_targets(&mut g, &[Target::Card(target)]);
    let invalid = material(&g, wrong);
    reject(&mut g, invalid);
    for id in [first, second] {
        let choice = material(&g, id);
        apply_raw_and_index(&mut g, choice);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    for id in [first, second, card] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert!(g.on_battlefield(target));
    settle(&mut g);
    assert_eq!(g.object_view(target).zone, Zone::Graveyard);
    assert!(g.observe(P).regeneration_shields.is_empty());
}

#[test]
fn death_bomb_checks_the_target_and_uses_its_last_controller() {
    let (_rules, mut g, target, _) = setup();
    let card = put(&mut g, P, "Death Bomb", Zone::Hand);
    let black = put(&mut g, Q, "Burglar Rat", Zone::Battlefield);
    reject(&mut g, Action::AnnounceCast { card });
    let fuel = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 3];
    act(&mut g, Action::AnnounceCast { card });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(black),
        },
    );
    choose_targets(&mut g, &[Target::Card(target)]);
    let cost = material(&g, fuel);
    apply_raw_and_index(&mut g, cost);
    pay(&mut g);
    assert_eq!(g.object_view(fuel).zone, Zone::Graveyard);
    let mut blinked = g.clone();
    blinked.move_object(target, Zone::Exile);
    blinked.move_object(target, Zone::Battlefield);
    settle(&mut blinked);
    assert_eq!(blinked.state.players[1].life, 20);
    let mut shield = g.clone();
    shield.set_counters(target, Counters::of(CounterKind::Shield, 1));
    settle(&mut shield);
    assert!(shield.on_battlefield(target));
    assert_eq!(shield.state.players[1].life, 18);
    assert_eq!(shield.observe(Q).regeneration_shields.len(), 1);
    settle(&mut g);
    assert_eq!(g.object_view(target).zone, Zone::Graveyard);
    assert_eq!(g.state.players[1].life, 18);
    assert_eq!(g.state.players[0].life, 20);
}

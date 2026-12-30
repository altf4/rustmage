//! Nonmana activation receipts and turn restrictions are keyed to the activating player.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::NonmanaAbilityActivatedBy(CastRelation::Opponent),
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_players(PlayerSet::EventPlayer, 1)],
    }],
    ..CardRules::EMPTY
};

const ACTIVATION: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    exhaust: false,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
};

const GRAVE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        cost: ActivationCost {
            exile_self: true,
            ..ActivationCost::ZERO
        },
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};

const LOYALTY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        loyalty: Some(1),
        ..ActivationCost::ZERO
    },
    sorcery: true,
    ..ACTIVATION
};
const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[LOYALTY, ACTIVATION],
    ..CardRules::EMPTY
};
const NONWALKER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[LOYALTY],
    ..CardRules::EMPTY
};
const RESTRICT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ProhibitPlayersCastingThisTurn(PlayerSet::Opponent),
            Instruction::ProhibitPlaneswalkerLoyaltyThisTurn(PlayerSet::Opponent),
        ],
    ),
    ..CardRules::EMPTY
};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn complete_announcement(g: &mut Game) {
    if g.legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(g);
    }
}

#[test]
fn a_committed_opposing_graveyard_activation_triggers_once_and_mana_never_does() {
    let gear = Card::from_name("Short Bow").unwrap();
    let bears = Card::from_name("Bear Cub").unwrap();
    let _scope = fixture_rules::activate(&[(gear, &OBSERVER), (bears, &GRAVE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let ours = spawn(&mut g, p, gear, Zone::Battlefield);
    let opposing = spawn(&mut g, p.other(), gear, Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    act(&mut g, Action::TapMana { card: land });
    assert!(g.state.stack.is_empty());
    let card = spawn(&mut g, p, bears, Zone::Graveyard);
    let checkpoint = g.snapshot();
    let action = activate(card, 0);
    let mut indexed = g.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    for branch in [&mut g, &mut indexed] {
        complete_announcement(branch);
        assert_eq!(branch.object_view(card).zone, Zone::Exile);
        assert_eq!(branch.state.stack.len(), 2);
        let trigger = branch.state.stack.last().unwrap();
        assert_eq!(trigger.source.unwrap().id, opposing);
        assert_eq!(trigger.event_player, Some(p));
        assert!(
            !branch
                .state
                .stack
                .iter()
                .any(|item| item.source.is_some_and(|s| s.id == ours))
        );
        settle(branch);
        assert_eq!(branch.state.players[p.index()].life, 19);
        assert_eq!(branch.state.players[p.other().index()].life, 20);
    }
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.object_view(card).zone, Zone::Graveyard);
}

#[test]
fn opponents_cannot_cast_or_activate_a_planeswalkers_loyalty_but_can_use_other_abilities() {
    let silencer = Card::from_name("Opt").unwrap();
    let walker_card = Card::from_name("Jace, the Perfected Mind").unwrap();
    let bear_card = Card::from_name("Bear Cub").unwrap();
    let _scope = fixture_rules::activate(&[
        (silencer, &RESTRICT),
        (walker_card, &WALKER),
        (bear_card, &NONWALKER),
    ]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut g = scenario(q);
        let walker = spawn(&mut g, q, walker_card, Zone::Battlefield);
        g.add_counter(walker, CounterKind::Loyalty, 3);
        let bear = spawn(&mut g, q, bear_card, Zone::Battlefield);
        let their_spell = put(&mut g, q, "Shock", Zone::Hand);
        let our_spell = put(&mut g, p, "Shock", Zone::Hand);
        assert!(g.legal_actions().contains(&activate(walker, 0)));
        act(&mut g, Action::Pass);
        let spell = spawn(&mut g, p, silencer, Zone::Hand);
        cast(&mut g, spell, None);
        settle(&mut g);
        assert_eq!(g.actor(), Some(q));
        assert!(g.observe(q).casting_prohibited);
        assert!(!g.observe(p).casting_prohibited);
        assert!(g.observe(p).players[q.index()].planeswalker_loyalty_prohibited);
        assert!(!g.observe(q).players[p.index()].planeswalker_loyalty_prohibited);
        reject(&mut g, Action::AnnounceCast { card: their_spell });
        reject(&mut g, activate(walker, 0));
        assert!(g.legal_actions().contains(&activate(walker, 1)));
        act(&mut g, activate(bear, 0));
        complete_announcement(&mut g);
        settle(&mut g);
        assert_eq!(g.counter_count(bear, CounterKind::Loyalty), 1);
        act(&mut g, Action::Pass);
        assert!(
            g.legal_actions()
                .contains(&Action::AnnounceCast { card: our_spell })
        );
        g.state.step = Step::Main2;
        let turn = g.state.turn;
        for _ in 0..20 {
            if g.state.turn != turn {
                break;
            }
            act(&mut g, Action::Pass);
        }
        assert_ne!(g.state.turn, turn);
        assert!(!g.observe(q).casting_prohibited);
        assert!(!g.observe(p).players[q.index()].planeswalker_loyalty_prohibited);
    }
}

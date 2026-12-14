use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const LOYALTY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    exhaust: false,
    cycling: false,
    cost: ActivationCost {
        loyalty: Some(1),
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    sorcery: true,
    once_per_turn: false,
};
const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        LOYALTY,
        ActivatedAbility {
            cost: ActivationCost::ZERO,
            ..LOYALTY
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SourceEntryTurnLoyaltyAtInstantSpeed],
    }],
    ..CardRules::EMPTY
};
const WALKER_ANYTIME: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SourceLoyaltyAtInstantSpeed],
    }],
    ..WALKER
};
fn activation(id: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card: id,
        ability,
        counter_payment: Counters::default(),
    }
}
fn priority(g: &mut Game, p: Player) {
    if g.actor() != Some(p) {
        act(g, Action::Pass);
    }
    assert_eq!(g.actor(), Some(p));
}

#[test]
fn instant_speed_loyalty_follows_its_source_without_waiving_the_turn_limit() {
    let walker = Card::from_name("The Eternal Wanderer").unwrap();
    let ordinary = Card::from_name("Kaito, Cunning Infiltrator").unwrap();
    let _rules = fixture_rules::activate(&[(walker, &WALKER_ANYTIME), (ordinary, &WALKER)]);
    let controller = Player::P0;
    let mut game = scenario(controller.other());
    game.state.step = Step::BeginCombat;
    let source = spawn(&mut game, controller, walker, Zone::Battlefield);
    let unrelated = spawn(&mut game, controller, ordinary, Zone::Battlefield);
    for id in [source, unrelated] {
        game.set_counters(id, Counters::of(CounterKind::Loyalty, 3));
    }
    game.state.entered_this_turn = None;
    priority(&mut game, controller);
    reject(&mut game, activation(unrelated, 0));
    reject(&mut game, activation(source, 1));
    let action = activation(source, 0);
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut branch = game.clone();
    branch.apply_index(controller, revision, index).unwrap();
    act(&mut game, action.clone());
    assert_eq!(branch.snapshot(), game.snapshot());
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    priority(&mut game, controller);
    reject(&mut game, action.clone());

    let turn = game.state.turn;
    game.state.step = Step::End;
    for _ in 0..6 {
        if game.state.turn != turn {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_ne!(game.state.turn, turn);
    game.state.step = Step::BeginCombat;
    priority(&mut game, controller);
    assert!(game.legal_actions().contains(&action));
}

#[test]
fn entry_turn_permission_applies_to_exact_loyalty_source_across_control_changes() {
    let walker = Card::from_name("The Eternal Wanderer").unwrap();
    let _rules = fixture_rules::activate(&[(walker, &WALKER)]);
    for p in [Player::P0, Player::P1] {
        let enemy = p.other();
        let mut g = scenario(enemy);
        g.state.step = Step::BeginCombat;
        let old = spawn(&mut g, p, walker, Zone::Battlefield);
        g.set_counters(old, Counters::of(CounterKind::Loyalty, 3));
        // The shared spawn helper records a fresh entry. This walker predates the turn.
        g.state.entered_this_turn = None;
        assert!(!g.entered_this_turn(g.object_ref(old)));
        let source = spawn(&mut g, p, walker, Zone::Hand);
        priority(&mut g, p);
        reject(&mut g, activation(old, 0));
        // Remove the prior incarnation before the legendary permanent enters.
        g.move_object(old, Zone::Exile);
        cast(&mut g, source, None);
        settle(&mut g);
        priority(&mut g, p);
        assert!(g.entered_this_turn(g.object_ref(source)));
        reject(&mut g, activation(source, 1));
        let snapshot = g.snapshot();
        let action = activation(source, 0);
        let revision = g.revision();
        let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
        let mut branch = g.clone();
        branch.apply_index(p, revision, index).unwrap();
        act(&mut g, action.clone());
        assert_eq!(branch.snapshot(), g.snapshot());
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        settle(&mut g);
        priority(&mut g, p);
        reject(&mut g, action.clone());
        branch.restore(&snapshot).unwrap();
        assert_eq!(
            branch.apply_index(p, revision, index),
            Err(Error::StaleRevision)
        );
        let mut later = branch.clone();
        later.state.step = Step::End;
        let turn = later.state.turn;
        for _ in 0..4 {
            if later.state.turn != turn {
                break;
            }
            act(&mut later, Action::Pass);
        }
        assert_ne!(later.state.turn, turn);
        assert!(!later.entered_this_turn(later.object_ref(source)));
        later.state.step = Step::BeginCombat;
        priority(&mut later, p);
        reject(&mut later, action.clone());
        branch.state.objects[source as usize].controller = enemy;
        branch.state.priority = enemy;
        act(&mut branch, action);
        if matches!(branch.state.pending, Pending::PayCosts { .. }) {
            pay(&mut branch);
        }
        settle(&mut branch);
        assert_eq!(branch.state.players[enemy.index()].life, 21);
    }
}

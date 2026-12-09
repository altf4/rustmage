//! Owner-relative delayed return, shared sacrifice choice, and a self-only attack restriction.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BLINK: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost {
        loyalty: Some(1),
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::Single(TargetSpec {
        rule: TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1 | 16,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        },
        min: 0,
        max: 1,
    }),
    program: &[Instruction::BlinkUntilOwnersEndStep],
    sorcery: true,
    once_per_turn: false,
};
const SWEEP: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        loyalty: Some(-4),
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::SacrificeCreaturesExceptOneChosenForEachPlayer],
    ..BLINK
};
const WALKER_RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[BLINK, SWEEP],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourcePlaneswalkerAttackLimit],
    }],
    ..CardRules::EMPTY
};
const OBSERVE_BATCH: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDiesBatch {
            filter: CreatureFilter {
                relation: -1,
                other: false,
                subtype: None,
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

fn walker_card() -> Card {
    Card::from_name("Ajani, Caller of the Pride").unwrap()
}

fn walker(game: &mut Game, player: Player) -> CardId {
    let card = spawn(game, player, walker_card(), Zone::Battlefield);
    game.add_counter(card, CounterKind::Loyalty, 5);
    card
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    let direct = Action::Activate {
        card,
        ability,
        target,
        payment: [0; 6],
        counter_payment: Counters::default(),
    };
    if game.legal_actions().contains(&direct) {
        act(game, direct);
        return;
    }
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn end_step(game: &mut Game, active: Player) {
    game.state.active = active;
    game.state.priority = active;
    game.begin_step(Step::End);
    game.prepare_triggers();
}

fn chosen(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}

#[test]
fn stolen_permanent_waits_for_owners_end_step_after_source_leaves() {
    let _rules = fixture_rules::activate(&[(walker_card(), &WALKER_RULES)]);
    let player = Player::P0;
    let owner = player.other();
    let mut game = scenario(player);
    let source = walker(&mut game, player);
    let permanent = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
    game.record_control(game.object_ref(permanent), player, None);
    assert_eq!(game.object_view(permanent).controller, player);
    let root = game.snapshot();
    activate(&mut game, source, 0, None);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 6);
    assert!(game.observe(player).delayed_returns.is_empty());
    game.restore(&root).unwrap();
    activate(&mut game, source, 0, Some(Target::Card(permanent)));
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 6);
    game.move_object(source, Zone::Graveyard);
    settle(&mut game);

    let exiled = game.object_ref(permanent);
    let scheduled = game.observe(player).delayed_returns;
    assert_eq!(scheduled.len(), 1);
    assert_eq!(scheduled[0].controller, player);
    assert_eq!(scheduled[0].end_step_player, Some(owner));
    assert_eq!(scheduled[0].returning.controller, owner);
    assert_eq!(scheduled[0].returning.object, exiled);
    end_step(&mut game, player);
    assert!(game.state.stack.is_empty());
    assert_eq!(game.object_view(permanent).zone, Zone::Exile);
    let checkpoint = game.snapshot();

    end_step(&mut game, owner);
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.kind, StackKind::DelayedReturn);
    assert_eq!(trigger.controller, player);
    settle(&mut game);
    assert!(game.observe(player).delayed_returns.is_empty());
    assert_eq!(game.object_view(permanent).zone, Zone::Battlefield);
    assert_eq!(game.object_view(permanent).controller, owner);
    assert_ne!(game.object_ref(permanent), exiled);

    game.restore(&checkpoint).unwrap();
    game.move_object(permanent, Zone::Graveyard);
    game.move_object(permanent, Zone::Exile);
    let newer = game.object_ref(permanent);
    assert_ne!(newer, exiled);
    end_step(&mut game, owner);
    settle(&mut game);
    assert_eq!(game.object_view(permanent).zone, Zone::Exile);
    assert_eq!(game.object_ref(permanent), newer);
}

#[test]
fn one_resolver_chooses_for_both_players_and_the_rest_are_sacrificed_together() {
    let observer = Card::from_name("Phyrexian Arena").unwrap();
    let _rules =
        fixture_rules::activate(&[(walker_card(), &WALKER_RULES), (observer, &OBSERVE_BATCH)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = walker(&mut game, player);
    spawn(&mut game, player, observer, Zone::Battlefield);
    let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let borrowed = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let other_foe = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.record_control(game.object_ref(borrowed), player, None);
    game.grant_keyword_effects(&[foe], game.object_ref(foe), Keywords::HEXPROOF);
    game.grant_keyword_effects(
        &[borrowed],
        game.object_ref(borrowed),
        Keywords::INDESTRUCTIBLE,
    );
    activate(&mut game, source, 1, None);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 1);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    game.move_object(source, Zone::Graveyard);
    passes(&mut game);
    assert_eq!(game.actor(), Some(player));
    reject(&mut game, Action::DeclineEffectPayment);

    let checkpoint = game.snapshot();
    let first = chosen(&game, foe);
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == first)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, first.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, first);
    assert_eq!(indexed.snapshot(), game.snapshot());

    assert_eq!(game.actor(), Some(player));
    let illegal = chosen(&game, other_foe);
    reject(&mut game, illegal);
    for card in [ally, borrowed, foe, other_foe] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
    let keep_ally = chosen(&game, ally);
    act(&mut game, keep_ally);
    assert_eq!(game.object_view(ally).zone, Zone::Battlefield);
    assert_eq!(game.object_view(foe).zone, Zone::Battlefield);
    assert_eq!(game.object_view(borrowed).zone, Zone::Graveyard);
    assert_eq!(game.object_view(borrowed).owner, opponent);
    assert_eq!(game.object_view(other_foe).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);
}

#[test]
fn sweep_skips_empty_cohorts_and_keeps_the_only_available_creature() {
    let _rules = fixture_rules::activate(&[(walker_card(), &WALKER_RULES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = walker(&mut game, player);
    let mut empty = game.clone();
    activate(&mut empty, source, 1, None);
    settle(&mut empty);
    assert_eq!(empty.counter_count(source, CounterKind::Loyalty), 1);

    let opponent = player.other();
    let foe = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    activate(&mut game, source, 1, None);
    passes(&mut game);
    let keep = chosen(&game, foe);
    assert_eq!(game.actor(), Some(player));
    assert_eq!(
        game.legal_actions()
            .into_iter()
            .filter(|action| *action != Action::Concede)
            .collect::<Vec<_>>(),
        vec![keep.clone()]
    );
    act(&mut game, keep);
    settle(&mut game);
    assert_eq!(game.object_view(foe).zone, Zone::Battlefield);
}

#[test]
fn attacker_cap_applies_only_to_the_exact_source_planeswalker() {
    let _rules = fixture_rules::activate(&[(walker_card(), &WALKER_RULES)]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let restricted = walker(&mut game, defender);
    let unrestricted = put(
        &mut game,
        defender,
        "Liliana, Dreadhorde General",
        Zone::Battlefield,
    );
    game.add_counter(unrestricted, CounterKind::Loyalty, 6);
    let attackers =
        std::array::from_fn::<_, 4, _>(|_| put(&mut game, player, "Bear Cub", Zone::Battlefield));
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    passes(&mut game);
    assert_eq!(game.state.pending, Pending::Attackers);

    let restricted = game.object_ref(restricted);
    let unrestricted = game.object_ref(unrestricted);
    let [first, second, third, fourth] = attackers;
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: first,
            defender: restricted,
        },
    );
    reject(
        &mut game,
        Action::AttackPlaneswalker {
            card: second,
            defender: restricted,
        },
    );
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: second,
            defender: unrestricted,
        },
    );
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: third,
            defender: unrestricted,
        },
    );
    act(&mut game, Action::Attack { card: fourth });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.attackers.len(), 4);
}

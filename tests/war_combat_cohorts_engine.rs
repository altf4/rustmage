//! Shared operations for the exact participants of a completed combat declaration.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const COMBATANT: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 1,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};
const fn combatant_sacrifice(amount: u16) -> Instruction {
    Instruction::ChooseObjects {
        kind: EffectChoiceKind::SacrificeDeclaredCombatants,
        players: PlayerSet::Targeted,
        filter: COMBATANT,
        amount,
        optional_skip: None,
    }
}
const TRIUMPH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CountAllKinds(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 64,
                    exclude: 0,
                    subtype: Some("Ajani"),
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
                minimum: 1,
                skip: 2,
            },
            combatant_sacrifice(2),
            Instruction::Skip(1),
            combatant_sacrifice(1),
        ],
    ),
    ..CardRules::EMPTY
};
const WALKER_BASE: BaseStatSetter = BaseStatSetter {
    power: Some(4),
    toughness: Some(4),
    own_turn: true,
    condition: None,
};
const ANIMATED_WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        base_stat_setter: Some(WALKER_BASE),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceCounterCreature {
                own_turn: true,
                kind: CounterKind::Loyalty,
                minimum: 0,
                form: SourceCreatureForm::AddCreature,
                subtypes: &["Human", "Soldier"],
                keywords: Keywords::NONE,
            },
            StaticAbilityFragment::BaseStatSetter(0, WALKER_BASE),
        ],
    }],
    ..CardRules::EMPTY
};
const LED_COHORT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledAttackWithAtLeastExceptPlaneswalkerSubtype {
            subtype: "Ajani",
            minimum: 2,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCountersOnDeclaredAttackers {
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};
const DEFEND_WALKERS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OpponentAttacksControlledPlaneswalker,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::DamagePlayers(PlayerSet::EventPlayer, 2),
            Instruction::GainLife(PlayerSet::Controller, 2),
        ],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn walker(game: &mut Game, player: Player, card: Card) -> CardId {
    let id = spawn(game, player, card, Zone::Battlefield);
    game.add_counter(id, CounterKind::Loyalty, 6);
    assert_ne!(game.object_view(id).kinds & 64, 0);
    id
}

fn start_attackers(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn enter_attacking(game: &mut Game, id: CardId, defender: CombatDefender) {
    let mut entry = game.entry_move(id, Zone::Battlefield, true);
    entry.attacking = Some(defender);
    game.stage_entries(vec![entry], None);
    game.advance_entries();
    assert!(game.object_view(id).attacking);
}

#[test]
fn triumph_choices_keep_exact_declared_attackers_and_apply_normal_sacrifice_replacements() {
    let walker_type = named("Ajani, Strength of the Pride");
    let _rules =
        fixture_rules::activate(&[(named("Opt"), &TRIUMPH), (walker_type, &ANIMATED_WALKER)]);
    let attacker = Player::P0;
    let caster = attacker.other();
    let mut game = scenario(attacker);
    let spell = put(&mut game, caster, "Opt", Zone::Hand);
    let first = put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
    let blinked = put(&mut game, attacker, "Hill Giant", Zone::Battlefield);
    let late = put(&mut game, attacker, "Goblin Piker", Zone::Hand);
    put(&mut game, caster, "Rest in Peace", Zone::Battlefield);
    let qualifying_walker = walker(&mut game, caster, walker_type);
    start_attackers(&mut game);
    for card in [first, second, blinked] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    let first = game.object_ref(first);
    let second = game.object_ref(second);
    game.remove_from_combat(first.card, first);
    game.move_object(blinked, Zone::Exile);
    game.move_object(blinked, Zone::Battlefield);
    enter_attacking(&mut game, late, CombatDefender::Player(caster));

    act(&mut game, Action::Pass);
    cast(&mut game, spell, Some(Target::Player(attacker)));
    let mut no_qualifying_walker = game.clone();
    no_qualifying_walker
        .change_controller(no_qualifying_walker.object_ref(qualifying_walker), attacker);
    for (mut branch, amount) in [(game, 2), (no_qualifying_walker, 1)] {
        pass_pair(&mut branch);
        let choice = branch.observe(attacker).effect_choice.unwrap();
        assert_eq!(choice.kind, EffectChoiceKind::SacrificeDeclaredCombatants);
        assert_eq!(choice.required[attacker.index()], amount);
        assert_eq!(choice.candidates, [first, second]);
        let blinked = branch.object_ref(blinked);
        reject(&mut branch, Action::Sacrifice { object: blinked });
        let action = Action::Sacrifice { object: first };
        let checkpoint = branch.snapshot();
        let index = branch
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut replay = branch.clone();
        replay
            .apply_index(attacker, branch.revision(), index)
            .unwrap();
        act(&mut branch, action.clone());
        assert_eq!(branch.snapshot(), replay.snapshot());
        replay.restore(&checkpoint).unwrap();
        act(&mut replay, action);
        assert_eq!(branch.snapshot(), replay.snapshot());
        if amount == 2 {
            assert_eq!(branch.object_view(first.card).zone, Zone::Battlefield);
            act(&mut branch, Action::Sacrifice { object: second });
            assert_eq!(branch.object_view(second.card).zone, Zone::Exile);
        } else {
            assert_eq!(branch.object_view(second.card).zone, Zone::Battlefield);
        }
        assert_eq!(branch.object_view(first.card).zone, Zone::Exile);
        assert_eq!(branch.object_view(late).zone, Zone::Battlefield);
    }
}

#[test]
fn triumph_choices_use_actual_blockers_and_reset_with_the_turn() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &TRIUMPH)]);
    let caster = Player::P1;
    let defender = caster.other();
    let mut game = scenario(caster);
    let spell = put(&mut game, caster, "Opt", Zone::Hand);
    let attacks = put(&mut game, caster, "Grizzly Bears", Zone::Battlefield);
    let blocks = put(&mut game, defender, "Hill Giant", Zone::Battlefield);
    let stays_out = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
    start_attackers(&mut game);
    act(&mut game, Action::Attack { card: attacks });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker: blocks,
            attacker: attacks,
        },
    );
    act(&mut game, Action::FinishBlockers);
    let blocker = game.object_ref(blocks);
    game.remove_from_combat(blocks, blocker);
    let mut next_turn = game.clone();
    game.state.players[caster.index()].mana = [8; 6];
    cast(&mut game, spell, Some(Target::Player(defender)));
    pass_pair(&mut game);
    assert_eq!(
        game.observe(defender).effect_choice.unwrap().candidates,
        [blocker]
    );
    act(&mut game, Action::Sacrifice { object: blocker });
    assert_eq!(game.object_view(blocks).zone, Zone::Graveyard);
    assert_eq!(game.object_view(stays_out).zone, Zone::Battlefield);

    // Repeat from before the first spell so the same blocker is still on the battlefield.
    next_turn.begin_step(Step::End);
    pass_pair(&mut next_turn);
    assert_eq!(next_turn.state.active, defender);
    assert_eq!(next_turn.state.pending, Pending::Priority);
    next_turn.state.players[caster.index()].mana = [8; 6];
    act(&mut next_turn, Action::Pass);
    cast(&mut next_turn, spell, Some(Target::Player(defender)));
    settle(&mut next_turn);
    assert_eq!(next_turn.object_ref(blocks), blocker);
    assert_eq!(next_turn.object_view(blocks).zone, Zone::Battlefield);
}

#[test]
fn attack_cohort_excludes_creatures_that_are_also_walkers_of_the_specified_subtype() {
    let walker_type = named("Ajani, Strength of the Pride");
    let leader_type = named("Chandra, Awakened Inferno");
    let _rules =
        fixture_rules::activate(&[(walker_type, &ANIMATED_WALKER), (leader_type, &LED_COHORT)]);
    let controller = Player::P0;
    let opponent = controller.other();
    let mut root = scenario(controller);
    let leader = walker(&mut root, controller, leader_type);
    let animated_walker = walker(&mut root, controller, walker_type);
    let first = put(&mut root, controller, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut root, controller, "Bear Cub", Zone::Battlefield);
    let reserve = put(&mut root, controller, "Hill Giant", Zone::Battlefield);
    let late = put(&mut root, controller, "Goblin Piker", Zone::Hand);
    assert_eq!(root.object_view(animated_walker).kinds & 65, 65);
    start_attackers(&mut root);
    act(
        &mut root,
        Action::Attack {
            card: animated_walker,
        },
    );
    act(&mut root, Action::Attack { card: first });
    let mut under = root.clone();
    act(&mut under, Action::FinishAttackers);
    assert!(under.state.stack.is_empty());

    act(&mut root, Action::Attack { card: second });
    act(&mut root, Action::Attack { card: reserve });
    act(&mut root, Action::FinishAttackers);
    assert_eq!(root.state.stack.len(), 1);
    assert_eq!(root.state.stack[0].source.unwrap().id, leader);
    let first_ref = root.object_ref(first);
    root.change_controller(first_ref, opponent);
    root.move_object(reserve, Zone::Exile);
    root.move_object(reserve, Zone::Battlefield);
    enter_attacking(&mut root, late, CombatDefender::Player(opponent));
    root.move_object(leader, Zone::Graveyard);
    settle(&mut root);
    for (card, counters) in [
        (first, 1),
        (second, 1),
        (reserve, 0),
        (animated_walker, 0),
        (late, 0),
    ] {
        assert_eq!(root.counter_count(card, CounterKind::PlusOne), counters);
    }
}

#[test]
fn oath_triggers_per_attacked_planeswalker_and_keeps_both_after_departures() {
    let _rules = fixture_rules::activate(&[(named("Leyline of Hope"), &DEFEND_WALKERS)]);
    let attacker = Player::P1;
    let defender = attacker.other();
    let mut game = scenario(attacker);
    let oath = put(&mut game, defender, "Leyline of Hope", Zone::Battlefield);
    let first = walker(&mut game, defender, named("Ajani, Strength of the Pride"));
    let second = walker(&mut game, defender, named("Chandra, Awakened Inferno"));
    let first_ref = game.object_ref(first);
    let second_ref = game.object_ref(second);
    let a = put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
    let c = put(&mut game, attacker, "Hill Giant", Zone::Battlefield);
    let d = put(&mut game, attacker, "Goblin Piker", Zone::Battlefield);
    start_attackers(&mut game);
    for (card, defender) in [(a, first_ref), (b, first_ref), (c, second_ref)] {
        act(&mut game, Action::AttackPlaneswalker { card, defender });
    }
    act(&mut game, Action::Attack { card: d });
    act(&mut game, Action::FinishAttackers);
    let triggered = &game.state.ordering_triggers;
    assert_eq!(triggered.len(), 2);
    assert!(
        triggered
            .iter()
            .all(|packet| packet.event_player == Some(attacker))
    );
    assert_eq!(
        triggered
            .iter()
            .map(|packet| packet.event_object.as_ref().unwrap().object)
            .collect::<Vec<_>>(),
        [first_ref, second_ref],
    );
    let trigger = triggered[0].id;
    act(&mut game, Action::PutTrigger { id: trigger });
    assert_eq!(game.state.stack.len(), 2);
    game.move_object(oath, Zone::Graveyard);
    game.move_object(first, Zone::Exile);
    game.change_controller(second_ref, attacker);
    settle(&mut game);
    assert_eq!(game.state.players[attacker.index()].life, 16);
    assert_eq!(game.state.players[defender.index()].life, 24);
}

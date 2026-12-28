//! Shared names, revealed library values, Raid and attachment provenance.
use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const DRAIN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::RevealTopToHandDrainManaValue],
    ),
    ..CardRules::EMPTY
};

#[test]
fn revealed_library_mana_value_is_shared_by_drain_without_a_draw() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &DRAIN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
    let revealed = put(&mut game, player, "Hill Giant", Zone::Library);
    let mut empty = game.clone();
    empty.state.players[player.index()].library.clear();

    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.object_view(revealed).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(revealed))
    );
    assert_eq!(game.state.players[player.index()].life, 24);
    assert_eq!(game.state.players[player.other().index()].life, 16);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);

    cast(&mut empty, spell, None);
    settle(&mut empty);
    assert!(empty.outcome().is_none());
    assert_eq!(empty.state.players[player.index()].life, 20);
    assert_eq!(empty.state.players[player.other().index()].life, 20);
}

const NAMED_RETURN: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 0,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::Name("Shivan Dragon"),
        })),
        program: &[
            Instruction::SacrificeSource,
            Instruction::ReturnGraveyardTargetsWithKeywordsUntilEndTurn(Keywords::HASTE),
        ],
    }],
    ..CardRules::EMPTY
};

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn exact_named_upkeep_target_fizzles_whole_trigger_and_uses_legal_departed_source() {
    let token = Card::from_catalogue_id(10915);
    let _rules = fixture_rules::activate(&[(token, &NAMED_RETURN)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let carrier = spawn(&mut game, player, token, Zone::Battlefield);
    let named = put(&mut game, player, "Shivan Dragon", Zone::Graveyard);
    let wrong_name = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let wrong_owner = put(&mut game, player.other(), "Shivan Dragon", Zone::Graveyard);
    game.begin_step(Step::Upkeep);
    game.give_priority();
    game.prepare_triggers();
    reject(&mut game, target(wrong_name));
    reject(&mut game, target(wrong_owner));
    act(&mut game, target(named));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }

    let mut invalidated = game.clone();
    invalidated.move_object(named, Zone::Hand);
    invalidated.move_object(named, Zone::Graveyard);
    settle(&mut invalidated);
    assert_eq!(invalidated.object_view(carrier).zone, Zone::Battlefield);
    assert_eq!(invalidated.object_view(named).zone, Zone::Graveyard);

    game.move_object(carrier, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(named).zone, Zone::Battlefield);
    assert!(game.object_view(named).keywords.contains(Keywords::HASTE));
}

const RAID_ENTRY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Attacked,
            amount: EntryCounterAmount::Fixed(1),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const RAID_END: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::DidNotAttackThisTurn,
            event: &TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeSource],
    }],
    ..CardRules::EMPTY
};

#[test]
fn raid_entry_and_inverse_end_step_read_actual_player_declarations() {
    let creature = Card::HillGiant;
    let source = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[(creature, &RAID_ENTRY), (source, &RAID_END)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let raider = spawn(&mut game, player, creature, Zone::Hand);
    let red = spawn(&mut game, player, source, Zone::Battlefield);
    let mut idle = game.clone();

    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    game.move_object(attacker, Zone::Graveyard);
    game.begin_step(Step::Main2);
    game.give_priority();
    for branch in [&mut game, &mut idle] {
        branch.state.players[player.index()].mana = [0, 0, 0, 4, 0, 0];
        cast(branch, raider, None);
        settle(branch);
        branch.begin_step(Step::End);
        branch.give_priority();
        branch.prepare_triggers();
        settle(branch);
    }
    assert_eq!(game.counter_count(raider, CounterKind::PlusOne), 1);
    assert_eq!(idle.counter_count(raider, CounterKind::PlusOne), 0);
    assert_eq!(game.object_view(red).zone, Zone::Battlefield);
    assert_eq!(idle.object_view(red).zone, Zone::Graveyard);
}

const AURA_DAMAGE: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageAttachedPermanent(1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(3, 0),
            StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn attachment_damage_uses_latest_exact_recipient_after_aura_departure() {
    let carrier = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(carrier, &AURA_DAMAGE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let aura = spawn(&mut game, player, carrier, Zone::Hand);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, aura, Some(Target::Card(first)));
    pass_pair(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(first))
    );
    let new_recipient = game.object_ref(second);
    game.state.objects[aura as usize].attached_to = Some(new_recipient);
    game.move_object(aura, Zone::Graveyard);

    let mut stale = game.clone();
    stale.move_object(second, Zone::Hand);
    stale.move_object(second, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(second).damage, 0);

    settle(&mut game);
    assert_eq!(game.object_view(first).damage, 0);
    assert_eq!(game.object_view(second).damage, 1);
}

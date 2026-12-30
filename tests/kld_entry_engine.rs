//! Entry-trigger multiplicity, live upkeep conditions and ordered library choices.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const DOUBLER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalArtifactOrCreatureEntryTriggers],
    }],
    ..CardRules::EMPTY
};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Enters {
            relation: CastRelation::Any,
            other: true,
            predicate: EntryPredicate::kinds(PERMANENT_KINDS),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};

const ORRERY: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalLandPlaysForEachPlayer(1)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::ActiveHandEmpty,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Active, AmountValue::Fixed(3))],
    }],
    ..CardRules::EMPTY
};

const PADEEM: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::ControlsGreatestArtifactManaValue,
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};

const CONSTRUCT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may_for(PlayerSet::Active, 1),
        Instruction::ArrangeLibrary {
            player: PlayerSet::Active,
            operation: LibraryArrangement::Scry,
            amount: AmountValue::Fixed(1),
        },
        Instruction::may_for(PlayerSet::Nonactive, 1),
        Instruction::ArrangeLibrary {
            player: PlayerSet::Nonactive,
            operation: LibraryArrangement::Scry,
            amount: AmountValue::Fixed(1),
        },
    ])],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn settle_ordered(game: &mut Game) {
    for _ in 0..30 {
        if game.state.stack.is_empty() && game.state.pending == Pending::Priority {
            return;
        }
        if game.state.pending == Pending::Priority {
            pass_pair(game);
        } else {
            choose(game, |action| matches!(action, Action::PutTrigger { .. }));
        }
    }
    panic!("entry triggers did not settle");
}

#[test]
fn opposing_artifact_creature_doubles_only_its_providers_controllers_triggers() {
    let observer = Card::from_name("Altar of the Pantheon").unwrap();
    let provider = Card::from_name("Fountain of Renewal").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &OBSERVER), (provider, &DOUBLER)]);
    let active = Player::P1;
    let boosted = active.other();
    let mut game = scenario(active);
    spawn(&mut game, boosted, provider, Zone::Battlefield);
    spawn(&mut game, boosted, provider, Zone::Battlefield);
    spawn(&mut game, boosted, observer, Zone::Battlefield);
    spawn(&mut game, active, observer, Zone::Battlefield);
    let creature = put(&mut game, active, "Ornithopter", Zone::Hand);
    let land = put(&mut game, active, "Island", Zone::Hand);
    cast(&mut game, creature, None);
    settle_ordered(&mut game);
    assert_eq!(game.state.players[boosted.index()].life, 23);
    assert_eq!(game.state.players[active.index()].life, 21);
    act(&mut game, Action::PlayLand { card: land });
    settle_ordered(&mut game);
    assert_eq!(game.state.players[boosted.index()].life, 24);
    assert_eq!(game.state.players[active.index()].life, 22);
}

#[test]
fn additional_land_plays_apply_to_either_active_player_and_stack() {
    let orrery = Card::from_name("Fountain of Renewal").unwrap();
    let _rules = fixture_rules::activate(&[(orrery, &ORRERY)]);
    for active in [Player::P0, Player::P1] {
        let mut game = scenario(active);
        for _ in 0..2 {
            spawn(&mut game, Player::P0, orrery, Zone::Battlefield);
        }
        let lands: Vec<_> = (0..4)
            .map(|_| put(&mut game, active, "Island", Zone::Hand))
            .collect();
        for &card in &lands[..3] {
            let action = Action::PlayLand { card };
            assert!(game.legal_actions().contains(&action));
            act(&mut game, action);
        }
        reject(&mut game, Action::PlayLand { card: lands[3] });
    }
}

#[test]
fn empty_hand_upkeep_checks_the_active_player_again_on_resolution() {
    let orrery = Card::from_name("Fountain of Renewal").unwrap();
    let _rules = fixture_rules::activate(&[(orrery, &ORRERY)]);
    let active = Player::P1;
    let mut game = scenario(active);
    spawn(&mut game, active.other(), orrery, Zone::Battlefield);
    put(&mut game, active.other(), "Island", Zone::Hand);
    game.begin_step(Step::Upkeep);
    assert_eq!(game.state.pending_triggers.len(), 1);
    game.prepare_triggers();
    let mut blocked = game.clone();
    put(&mut blocked, active, "Island", Zone::Hand);
    settle(&mut blocked);
    assert_eq!(blocked.state.players[active.index()].library.len(), 8);
    settle(&mut game);
    assert_eq!(game.state.players[active.index()].library.len(), 5);
    assert_eq!(game.state.players[active.other().index()].library.len(), 8);
}

#[test]
fn greatest_artifact_mana_value_distinguishes_zero_from_no_artifact_and_rechecks() {
    let source = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[(source, &PADEEM)]);
    let active = Player::P0;
    let mut game = scenario(active);
    spawn(&mut game, active, source, Zone::Battlefield);
    game.begin_step(Step::Upkeep);
    assert!(game.state.pending_triggers.is_empty());
    put(&mut game, active, "Ornithopter", Zone::Battlefield);
    put(&mut game, active.other(), "Ornithopter", Zone::Battlefield);
    game.begin_step(Step::Upkeep);
    assert_eq!(game.state.pending_triggers.len(), 1);
    game.prepare_triggers();
    let mut blocked = game.clone();
    put(
        &mut blocked,
        active.other(),
        "Mind Stone",
        Zone::Battlefield,
    );
    settle(&mut blocked);
    assert_eq!(blocked.state.players[active.index()].library.len(), 8);
    settle(&mut game);
    assert_eq!(game.state.players[active.index()].library.len(), 7);
}

#[test]
fn both_players_receive_optional_scry_in_active_player_order() {
    let source = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[(source, &CONSTRUCT)]);
    for active in [Player::P0, Player::P1] {
        let mut game = scenario(active);
        let card = spawn(&mut game, active, source, Zone::Hand);
        cast(&mut game, card, None);
        pass_pair(&mut game);
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(active));
        act(&mut game, Action::ChooseOptional { accept: false });
        assert_eq!(game.actor(), Some(active.other()));
        let before = game.snapshot();
        let accept = Action::ChooseOptional { accept: true };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == accept)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(active.other(), game.revision(), index)
            .unwrap();
        act(&mut game, accept);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert!(game.observe(active).library_choice.is_none());
        let top = *game.state.players[active.other().index()]
            .library
            .last()
            .unwrap();
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: top,
                destination: LibraryDestination::Bottom,
            },
        );
        assert_eq!(game.state.players[active.other().index()].library[0], top);
        game.restore(&before).unwrap();
        assert_eq!(game.snapshot(), before);
    }
}

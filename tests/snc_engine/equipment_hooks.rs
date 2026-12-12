use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const BLOCKER_GEAR: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::BlockingSource,
        })),
        program: &[Instruction::Damage(1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentActivation {
            ability: 0,
            tap_attachment: false,
        }],
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const END_STEP_EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::TapSource],
    }],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::AttachmentTrigger(0),
                StaticAbilityFragment::AttachmentStats(Stats {
                    power: 3,
                    toughness: 3,
                }),
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttachedUntap(
                UntapRestriction::ControllerStep,
            )],
        },
    ],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 3,
                toughness: 3,
            },
            keywords: Keywords::NONE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn choose_target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn equipment_grant_targets_only_creatures_blocking_the_ability_source() {
    let definition = Card::from_name("Lavaspur Boots").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &BLOCKER_GEAR)]);
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let companion = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut game, enemy, "Bear Cub", Zone::Battlefield);
    let unrelated = put(&mut game, enemy, "Bear Cub", Zone::Battlefield);
    let gear = spawn(&mut game, enemy, definition, Zone::Battlefield);
    let attacker_ref = game.object_ref(attacker);
    let grantor = game.object_ref(gear);
    assert!(game.attach_equipment(grantor, attacker_ref));
    let activation = Action::AnnounceAttachedAbility {
        grantor,
        ability: 0,
    };
    reject(&mut game, activation.clone());

    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::Attack { card: companion });
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Block { blocker, attacker });
    act(
        &mut game,
        Action::Block {
            blocker: unrelated,
            attacker: companion,
        },
    );
    act(&mut game, Action::FinishBlockers);
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
    assert_eq!(game.actor(), Some(player));
    assert_eq!(
        game.apply(enemy, activation.clone()),
        Err(Error::WrongActor)
    );
    act(&mut game, activation);
    reject(&mut game, choose_target(unrelated));
    reject(&mut game, choose_target(attacker));

    let chosen = choose_target(blocker);
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == chosen)
        .unwrap();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, chosen);
    assert_eq!(game.snapshot(), indexed.snapshot());
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    let packet = game.state.stack.last().unwrap();
    assert_eq!(packet.source.unwrap().object, attacker_ref);
    assert_eq!(packet.controller, player);

    let mut source_gone = game.clone();
    source_gone.move_object(attacker, Zone::Exile);
    settle(&mut source_gone);
    assert_eq!(source_gone.object_view(blocker).damage, 0);

    let mut gear_gone = game.clone();
    gear_gone.move_object(gear, Zone::Graveyard);
    settle(&mut gear_gone);
    assert_eq!(gear_gone.object_view(blocker).damage, 1);
    assert_eq!(gear_gone.object_view(unrelated).damage, 0);

    game.restore(&saved).unwrap();
    assert!(game.legal_actions().contains(&choose_target(blocker)));
}

#[test]
fn a_granted_end_step_trigger_belongs_to_the_wearer_and_outlives_detachment() {
    let definition = Card::from_name("Lavaspur Boots").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &END_STEP_EQUIPMENT)]);
    let owner = Player::P0;
    let wearer = owner.other();
    let mut game = scenario(owner);
    let creature = put(&mut game, wearer, "Bear Cub", Zone::Battlefield);
    let recipient = game.object_ref(creature);
    let equipment = spawn(&mut game, owner, definition, Zone::Battlefield);
    let source = game.object_ref(equipment);
    assert!(game.attach_equipment(source, recipient));
    assert_eq!(game.object_view(creature).power, 5);
    assert_eq!(game.object_view(creature).toughness, 5);

    game.begin_step(Step::End);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    game.state.active = wearer;
    game.state.priority = wearer;

    let mut blanked = game.clone();
    blanked.remove_abilities_exact(&[recipient], source, owner, AnimationDuration::Permanent);
    blanked.begin_step(Step::End);
    blanked.prepare_triggers();
    assert!(blanked.state.stack.is_empty());
    assert_eq!(blanked.object_view(creature).power, 5);

    game.begin_step(Step::End);
    game.prepare_triggers();
    let [trigger] = game.state.stack.as_slice() else {
        panic!("one granted end-step trigger");
    };
    assert_eq!(trigger.controller, wearer);
    assert_eq!(trigger.source.unwrap().object, recipient);

    let mut detached = game.clone();
    detached.move_object(equipment, Zone::Graveyard);
    settle(&mut detached);
    assert!(detached.object_view(creature).tapped);
    assert_eq!(detached.object_view(creature).power, 2);

    let mut blinked = game.clone();
    blinked.move_object(creature, Zone::Exile);
    blinked.move_object(creature, Zone::Battlefield);
    settle(&mut blinked);
    assert!(!blinked.object_view(creature).tapped);

    settle(&mut game);
    assert!(game.object_view(creature).tapped);
    assert!(!game.untap_active_player());
    assert!(game.object_view(creature).tapped);
    // Effect untaps do not contribute to the turn-based untap receipt.
    assert_eq!(
        game.untap_objects(&[creature], untap_rules::UntapCause::Effect),
        0
    );
    assert!(!game.object_view(creature).tapped);
}

//! Exact trigger multiplicity follows actual sources and matched entry events.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const END_TRIGGER: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::AtStep {
        step: TriggerStep::End,
        relation: CastRelation::Any,
        guard: StepGuard::Always,
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
};
const CLOUD: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[END_TRIGGER],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalTriggers {
            scope: AdditionalTriggerScope::SourceAndAttachedEquipment,
            condition: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[END_TRIGGER],
    ..CardRules::EMPTY
};

fn packets(game: &mut Game, source: CardId) -> Vec<SpellView> {
    game.expand_trigger_multiplicity();
    let mut rows: Vec<_> = game
        .state
        .stack
        .iter()
        .chain(&game.state.pending_triggers)
        .chain(&game.state.ordering_triggers)
        .filter(|item| {
            item.source
                .is_some_and(|source_view| source_view.id == source)
        })
        .cloned()
        .collect();
    rows.sort_unstable_by_key(|item| item.id);
    assert!(rows.windows(2).all(|pair| pair[0].id != pair[1].id));
    assert!(rows.iter().all(|item| !item.is_copy));
    rows
}

fn end_step(game: &mut Game) {
    game.state.step = Step::Main2;
    game.give_priority();
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.state.step, Step::End);
}

#[test]
fn equipped_source_and_even_foreign_attached_equipment_each_double() {
    let cloud = Card::from_name("Cloud, Midgar Mercenary").unwrap();
    let equipment = Card::from_name("Swiftfoot Boots").unwrap();
    let _rules = fixture_rules::activate(&[(cloud, &CLOUD), (equipment, &EQUIPMENT)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, cloud, Zone::Battlefield);
    let foreign = spawn(&mut game, opponent, equipment, Zone::Battlefield);
    let loose = spawn(&mut game, player, equipment, Zone::Battlefield);
    let source_ref = game.object_ref(source);
    let mut unequipped = game.clone();
    assert!(game.attach_equipment(game.object_ref(foreign), source_ref));
    let mut blanked = game.clone();
    blanked.remove_abilities_exact(
        &[source_ref],
        source_ref,
        player,
        AnimationDuration::EndOfTurn,
    );

    end_step(&mut game);
    assert_eq!(packets(&mut game, source).len(), 2);
    let opposing = packets(&mut game, foreign);
    assert_eq!(opposing.len(), 2);
    assert!(opposing.iter().all(|item| item.controller == opponent));
    assert_eq!(packets(&mut game, loose).len(), 1);

    end_step(&mut unequipped);
    assert_eq!(packets(&mut unequipped, source).len(), 1);
    assert_eq!(packets(&mut unequipped, foreign).len(), 1);
    end_step(&mut blanked);
    assert!(packets(&mut blanked, source).is_empty());
    assert_eq!(packets(&mut blanked, foreign).len(), 1);
}

const BIRD: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        ..END_TRIGGER
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalTriggers {
            scope: AdditionalTriggerScope::ControlledLandOrSubtypeEntry("Bird"),
            condition: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
const WATCHER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::PermanentEntersYou {
                kinds: 1 | 2,
                nontoken: true,
                subtype: None,
                include_source: false,
            },
            ..END_TRIGGER
        },
        TriggeredAbility {
            condition: TriggerCondition::TokensEnterYou,
            ..END_TRIGGER
        },
    ],
    ..CardRules::EMPTY
};

fn enter_together(game: &mut Game, entrants: &[CardId]) {
    let moves = entrants
        .iter()
        .map(|&entrant| game.entry_move(entrant, Zone::Battlefield, false))
        .collect();
    game.stage_entries(moves, None);
    while let Some(action) = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::ChooseEntryTimestamp { .. }))
    {
        act(game, action);
    }
}

#[test]
fn a_simultaneous_bird_or_land_entry_counts_each_provider_once() {
    let bird = Card::from_name("Traveling Chocobo").unwrap();
    let observer = Card::from_name("Swiftfoot Boots").unwrap();
    let _rules = fixture_rules::activate(&[(bird, &BIRD), (observer, &WATCHER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let monitor = spawn(&mut game, player, observer, Zone::Battlefield);
    let first = spawn(&mut game, player, bird, Zone::Hand);
    let second = spawn(&mut game, player, bird, Zone::Hand);
    let land = put(&mut game, player, "Forest", Zone::Hand);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let rival = spawn(&mut game, player.other(), bird, Zone::Hand);
    enter_together(&mut game, &[first, second, land, creature, rival]);

    assert_eq!(packets(&mut game, first).len(), 3);
    assert_eq!(packets(&mut game, second).len(), 3);
    assert_eq!(packets(&mut game, rival).len(), 2);
    let watched = packets(&mut game, monitor);
    for (entrant, count) in [
        (first, 3),
        (second, 3),
        (land, 3),
        (creature, 1),
        (rival, 0),
    ] {
        let reference = game.object_ref(entrant);
        assert_eq!(
            watched
                .iter()
                .filter(|item| item.entering_object == Some(reference))
                .count(),
            count
        );
    }
}

#[test]
fn two_birds_in_one_token_batch_do_not_multiply_the_batch_twice() {
    let bird = Card::from_name("Traveling Chocobo").unwrap();
    let observer = Card::from_name("Swiftfoot Boots").unwrap();
    let _rules = fixture_rules::activate(&[(bird, &BIRD), (observer, &WATCHER)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let monitor = spawn(&mut game, player, observer, Zone::Battlefield);
    spawn(&mut game, player, bird, Zone::Battlefield);
    let start = game.state.objects.len() as CardId;
    game.create_tokens(player, Card::from_catalogue_id(5269), 2, false);
    for id in [start, start + 1] {
        assert!(game.object_view(id).has_subtype("Bird"));
    }
    assert_eq!(packets(&mut game, monitor).len(), 2);
}

const ENTRY_MULTIPLIER_AND_PROHIBITION: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AdditionalTriggers {
                scope: AdditionalTriggerScope::ControlledPermanentEntry,
                condition: StatValue::Fixed(1),
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentPermanentEntryTriggersProhibited],
        },
    ],
    ..CardRules::EMPTY
};

const ANY_CREATURE_ENTERS: TriggerCondition = TriggerCondition::CreatureEnters {
    relation: CastRelation::Any,
    other: false,
};
const ENTRY_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: ANY_CREATURE_ENTERS,
            ..END_TRIGGER
        },
        END_TRIGGER,
    ],
    ..CardRules::EMPTY
};
const GRAVEYARD_ENTRY_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &ANY_CREATURE_ENTERS,
        },
        ..END_TRIGGER
    }],
    ..CardRules::EMPTY
};
const SELF_ENTRY_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        ..END_TRIGGER
    }],
    ..CardRules::EMPTY
};

fn pass_priority_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn settle_entry_triggers(game: &mut Game) {
    let queued = game.state.stack.len()
        + game.state.pending_triggers.len()
        + game.state.ordering_triggers.len();
    // Each packet can require a stack-order choice followed by two passes.
    for _ in 0..=3 * queued {
        if game.state.stack.is_empty()
            && game.state.pending_triggers.is_empty()
            && game.state.ordering_triggers.is_empty()
            && game.state.pending == Pending::Priority
        {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!(
        "failed to settle {queued} initial entry packets in {:?}",
        game.state.pending
    );
}

#[test]
fn entry_trigger_rules_use_observer_controller_and_zone() {
    let provider = Card::from_name("Traveling Chocobo").unwrap();
    let observer = Card::from_name("Swiftfoot Boots").unwrap();
    let graveyard = Card::from_name("Hill Giant").unwrap();
    let entrant = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[
        (provider, &ENTRY_MULTIPLIER_AND_PROHIBITION),
        (observer, &ENTRY_OBSERVER),
        (graveyard, &GRAVEYARD_ENTRY_OBSERVER),
        (entrant, &SELF_ENTRY_OBSERVER),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut root = scenario(opponent);
        let source = spawn(&mut root, player, provider, Zone::Battlefield);
        let own = spawn(&mut root, player, observer, Zone::Battlefield);
        let opposing = spawn(&mut root, opponent, observer, Zone::Battlefield);
        let in_graveyard = spawn(&mut root, opponent, graveyard, Zone::Graveyard);
        let spell = spawn(&mut root, opponent, entrant, Zone::Hand);
        let source_ref = root.object_ref(source);
        for (mut branch, own_count, opposing_count, self_count) in [
            (root.clone(), 2, 0, 0),
            (
                {
                    let mut blanked = root.clone();
                    blanked.remove_abilities_exact(
                        &[source_ref],
                        source_ref,
                        player,
                        AnimationDuration::EndOfTurn,
                    );
                    blanked
                },
                1,
                1,
                1,
            ),
            (
                {
                    let mut departed = root.clone();
                    departed.move_object(source, Zone::Graveyard);
                    departed
                },
                1,
                1,
                1,
            ),
            (
                {
                    let mut opposing_provider = root.clone();
                    spawn(
                        &mut opposing_provider,
                        opponent,
                        provider,
                        Zone::Battlefield,
                    );
                    opposing_provider
                },
                0,
                0,
                0,
            ),
        ] {
            cast(&mut branch, spell, None);
            pass_priority_pair(&mut branch);
            assert!(branch.on_battlefield(spell));
            assert_eq!(packets(&mut branch, own).len(), own_count);
            assert_eq!(packets(&mut branch, opposing).len(), opposing_count);
            assert_eq!(packets(&mut branch, spell).len(), self_count);
            assert_eq!(packets(&mut branch, in_graveyard).len(), 1);
            settle_entry_triggers(&mut branch);
            assert_eq!(
                branch.state.players[player.index()].life,
                20 + own_count as i128
            );
            assert_eq!(
                branch.state.players[opponent.index()].life,
                21 + (opposing_count + self_count) as i128
            );
            end_step(&mut branch);
            assert_eq!(packets(&mut branch, own).len(), 1);
            assert_eq!(packets(&mut branch, opposing).len(), 1);
        }
    }
}

const ENTRY_BLINK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 3,
            max: 3,
        }),
        &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};
const SIMULTANEOUS_ENTRY_OBSERVER: CardRules = CardRules {
    triggers: &[
        ENTRY_OBSERVER.triggers[0],
        TriggeredAbility {
            condition: TriggerCondition::FilteredEntersBatchYou {
                predicate: EntryPredicate::Kinds(1),
                other: false,
            },
            ..END_TRIGGER
        },
        TriggeredAbility {
            condition: TriggerCondition::NontokenCreaturesEnterFromExile,
            ..END_TRIGGER
        },
    ],
    ..ENTRY_OBSERVER
};

#[test]
fn simultaneous_entry_uses_provider_and_observers_from_the_completed_batch() {
    let provider = Card::from_name("Traveling Chocobo").unwrap();
    let observer = Card::from_name("Swiftfoot Boots").unwrap();
    let blink = Card::from_name("Kellan's Lightblades").unwrap();
    let _rules = fixture_rules::activate(&[
        (provider, &ENTRY_MULTIPLIER_AND_PROHIBITION),
        (observer, &SIMULTANEOUS_ENTRY_OBSERVER),
        (blink, &ENTRY_BLINK),
        (Card::GrizzlyBears, &SELF_ENTRY_OBSERVER),
    ]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, provider, Zone::Battlefield);
    let own = spawn(&mut game, player, observer, Zone::Battlefield);
    let opposing = spawn(&mut game, opponent, observer, Zone::Battlefield);
    let first = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let second = spawn(&mut game, opponent, Card::GrizzlyBears, Zone::Battlefield);
    let spell = spawn(&mut game, player, blink, Zone::Hand);
    let pre_blink = [source, first, second].map(|id| game.object_ref(id));
    announce(&mut game, spell, &[first, second, source].map(Target::Card));
    pass_priority_pair(&mut game);
    while let Some(action) = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::ChooseEntryTimestamp { .. }))
    {
        act(&mut game, action);
    }
    for old in pre_blink {
        assert!(game.on_battlefield(old.card));
        assert_ne!(game.object_ref(old.card), old);
    }
    let watchers = packets(&mut game, own);
    assert_eq!(watchers.len(), 10);
    for id in [first, second, source] {
        let object = game.object_ref(id);
        assert_eq!(
            watchers
                .iter()
                .filter(|item| item.entering_object == Some(object))
                .count(),
            2,
        );
    }
    for ability in [1, 2] {
        assert_eq!(
            watchers
                .iter()
                .filter(|item| item.kind == StackKind::TriggeredAbility { ability })
                .count(),
            2,
        );
    }
    assert!(packets(&mut game, opposing).is_empty());
    assert_eq!(packets(&mut game, first).len(), 2);
    assert!(packets(&mut game, second).is_empty());

    // The provider leaving after the event cannot undo the queued instances.
    game.move_object(source, Zone::Exile);
    settle_entry_triggers(&mut game);
    assert_eq!(game.state.players[player.index()].life, 32);
    assert_eq!(game.state.players[opponent.index()].life, 20);
}

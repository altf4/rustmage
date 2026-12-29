//! Exact optional sacrifices and independent reflexive triggers.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const ANY_PERMANENT: SacrificeFilter = SacrificeFilter::ANY;
const CREATURE: TargetRule = TargetRule::OPPOSING_CREATURE;
const TORCH: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MaySacrifice {
                    filter: SacrificeFilter {
                        source_only: true,
                        ..ANY_PERMANENT
                    },
                    relative_to_grantor: true,
                    skip_if_unpaid: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
            program: &[Instruction::damage(2)],
        },
    ],
    ..CardRules::EMPTY
};
const BONUS: Stats = Stats {
    power: 3,
    toughness: 0,
};
const BLUNDERBUSS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
        },
    ],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MaySacrifice {
                    filter: SacrificeFilter {
                        kinds: 16,
                        other: true,
                        ..ANY_PERMANENT
                    },
                    relative_to_grantor: true,
                    skip_if_unpaid: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::Single(TargetSpec::one(CREATURE)),
            program: &[Instruction::Damage(AmountValue::SourcePower)],
        },
    ],
    ..CardRules::EMPTY
};
const LIFELINK_ARTIFACT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::LIFELINK,
    ..CardRules::EMPTY
};
const LARGE_BLOCKER: CardRules = CardRules {
    effect: Effect::Creature(3, 12),
    ..CardRules::EMPTY
};

const SACRIFICE_ANOTHER_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MaySacrifice {
                    filter: SacrificeFilter {
                        kinds: 1,
                        other: true,
                        ..ANY_PERMANENT
                    },
                    relative_to_grantor: false,
                    skip_if_unpaid: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::Single(TargetSpec::one(CREATURE)),
            program: &[Instruction::Destroy],
        },
    ],
    ..CardRules::EMPTY
};
const SACRIFICE_VAMPIRE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            loyalty: Some(1),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MaySacrifice {
                filter: SacrificeFilter {
                    subtype: Some("Vampire"),
                    ..ANY_PERMANENT
                },
                relative_to_grantor: false,
                skip_if_unpaid: 1,
            },
            Instruction::Reflexive { ability: 0 },
        ],
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        program: &[Instruction::damage(3), Instruction::gain_life(3)],
    }],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const KINDRED_CHANGELING: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::CHANGELING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::Changeling],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn attack(game: &mut Game, bearer: ObjectRef, grantor: ObjectRef) {
    assert!(game.attach_equipment(grantor, bearer));
    pass_pair(game);
    pass_pair(game);
    act(game, Action::Attack { card: bearer.card });
    act(game, Action::FinishAttackers);
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.kind, StackKind::TriggeredAbility { ability: 0 });
    assert_eq!(trigger.source.unwrap().object, bearer);
    assert_eq!(
        trigger.attachment_trigger.as_ref().unwrap().grantor,
        grantor
    );
    assert!(trigger.targets.is_empty());
}

fn choose_reflexive_target(game: &mut Game, bearer: ObjectRef, target: Target) {
    act(game, Action::ChooseTarget { target });
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.kind, StackKind::TriggeredAbility { ability: 1 });
    assert_eq!(trigger.source.unwrap().object, bearer);
    assert_eq!(trigger.targets[0].target, target);
}

#[test]
fn exact_grantor_is_optional_and_can_be_sacrificed_after_reattachment() {
    let _rules = fixture_rules::activate(&[
        (named("Short Bow"), &TORCH),
        (named("Gingerbrute"), &LIFELINK_ARTIFACT),
    ]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut root = scenario(player);
        put(&mut root, other, "Rest in Peace", Zone::Battlefield);
        let gear = put(&mut root, player, "Short Bow", Zone::Battlefield);
        let second = put(&mut root, player, "Short Bow", Zone::Battlefield);
        let attacker = put(&mut root, player, "Gingerbrute", Zone::Battlefield);
        let new_bearer = put(&mut root, other, "Bear Cub", Zone::Battlefield);
        let grantor = root.object_ref(gear);
        let bearer = root.object_ref(attacker);
        attack(&mut root, bearer, grantor);

        let mut stolen = root.clone();
        stolen.record_control(grantor, other, None);
        pass_pair(&mut stolen);
        assert_eq!(stolen.state.pending, Pending::Priority);
        assert!(stolen.state.stack.is_empty());
        assert_eq!(stolen.object_view(gear).zone, Zone::Battlefield);

        let mut returned = root.clone();
        returned.move_object(gear, Zone::Graveyard);
        returned.move_object(gear, Zone::Battlefield);
        let new_grantor = returned.object_ref(gear);
        assert_ne!(new_grantor, grantor);
        assert!(returned.attach_equipment(new_grantor, bearer));
        pass_pair(&mut returned);
        assert_eq!(returned.state.pending, Pending::Priority);
        assert!(returned.state.stack.is_empty());

        assert!(root.attach_equipment(grantor, root.object_ref(new_bearer)));
        pass_pair(&mut root);
        assert_eq!(root.actor(), Some(player));
        assert_eq!(root.state.pending, Pending::EffectChoice { player });
        let action = Action::Sacrifice { object: grantor };
        let wrong = Action::Sacrifice {
            object: root.object_ref(second),
        };
        reject(&mut root, wrong);
        assert!(
            root.legal_actions()
                .iter()
                .all(|a| !matches!(a, Action::ChooseTarget { .. }))
        );

        let mut declined = root.clone();
        act(&mut declined, Action::DeclineEffectPayment);
        assert!(declined.state.stack.is_empty());
        assert_eq!(declined.object_view(gear).zone, Zone::Battlefield);

        let saved = root.snapshot();
        let revision = root.revision();
        let index = root
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut raw = root.clone();
        let mut indexed = root;
        act(&mut raw, action.clone());
        indexed.apply_index(player, revision, index).unwrap();
        assert_eq!(raw.snapshot(), indexed.snapshot());
        for branch in [&mut raw, &mut indexed] {
            assert_eq!(branch.object_view(gear).zone, Zone::Exile);
            assert_eq!(branch.object_view(second).zone, Zone::Battlefield);
            choose_reflexive_target(branch, bearer, Target::Player(other));
            settle(branch);
            assert_eq!(branch.state.players[other.index()].life, 18);
            assert_eq!(branch.state.players[player.index()].life, 22);
        }
        assert_eq!(raw.snapshot(), indexed.snapshot());
        indexed.restore(&saved).unwrap();
        assert_eq!(
            indexed.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
        assert!(indexed.legal_actions().contains(&action));
    }
}

#[test]
fn another_artifact_can_be_the_bearer_or_a_new_incarnation_of_the_grantor() {
    let _rules = fixture_rules::activate(&[
        (named("Short Bow"), &BLUNDERBUSS),
        (named("Gingerbrute"), &LIFELINK_ARTIFACT),
        (named("Grizzly Bears"), &LARGE_BLOCKER),
    ]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let gear = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let duplicate = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let enemy_gear = put(&mut game, other, "Short Bow", Zone::Battlefield);
        let attacker = put(&mut game, player, "Gingerbrute", Zone::Battlefield);
        let nonartifact = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let target = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
        let grantor = game.object_ref(gear);
        let bearer = game.object_ref(attacker);
        attack(&mut game, bearer, grantor);

        let mut returned = game.clone();
        returned.move_object(gear, Zone::Graveyard);
        returned.move_object(gear, Zone::Battlefield);
        let current = returned.object_ref(gear);
        assert_ne!(grantor, current);
        pass_pair(&mut returned);
        act(&mut returned, Action::Sacrifice { object: current });
        choose_reflexive_target(&mut returned, bearer, Target::Card(target));
        returned.state.objects[attacker as usize].growth.power += 2;
        settle(&mut returned);
        assert_eq!(returned.object_view(target).damage, 4);

        game.state.objects[attacker as usize].growth.power += 2;
        pass_pair(&mut game);
        for excluded in [
            grantor,
            game.object_ref(nonartifact),
            game.object_ref(enemy_gear),
        ] {
            reject(&mut game, Action::Sacrifice { object: excluded });
        }
        assert!(game.legal_actions().contains(&Action::Sacrifice {
            object: game.object_ref(duplicate),
        }));
        act(&mut game, Action::Sacrifice { object: bearer });
        assert_eq!(game.object_view(attacker).zone, Zone::Graveyard);
        choose_reflexive_target(&mut game, bearer, Target::Card(target));
        settle(&mut game);
        assert_eq!(game.object_view(target).damage, 7);
        assert_eq!(game.state.players[player.index()].life, 27);
    }
}

#[test]
fn optional_other_creature_sacrifice_precedes_the_reflexive_target() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SACRIFICE_ANOTHER_CREATURE)]);
    let player = Player::P0;
    for has_target in [false, true] {
        let mut game = scenario(player);
        put(
            &mut game,
            player.other(),
            "Rest in Peace",
            Zone::Battlefield,
        );
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        let ally = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let enemy =
            has_target.then(|| put(&mut game, player.other(), "Bear Cub", Zone::Battlefield));
        let source = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        cast(&mut game, source, None);
        pass_pair(&mut game);
        assert!(game.state.stack.last().unwrap().targets.is_empty());
        pass_pair(&mut game);

        assert_eq!(game.state.pending, Pending::EffectChoice { player });
        let public = game.observe(player.other()).effect_choice.unwrap();
        assert!(public.optional);
        assert_eq!(public.candidates, [game.object_ref(ally)]);
        let source = game.object_ref(source);
        for illegal in [source.card, land].into_iter().chain(enemy) {
            let object = game.object_ref(illegal);
            assert!(!game.legal_actions().contains(&Action::Sacrifice { object }));
            reject(&mut game, Action::Sacrifice { object });
        }

        let mut declined = game.clone();
        act(&mut declined, Action::DeclineEffectPayment);
        assert_eq!(declined.state.pending, Pending::Priority);
        assert!(declined.state.stack.is_empty());
        assert_eq!(declined.object_view(ally).zone, Zone::Battlefield);

        let sacrificed = game.object_ref(ally);
        act(&mut game, Action::Sacrifice { object: sacrificed });
        assert_eq!(game.object_view(ally).zone, Zone::Exile);
        assert_eq!(game.object_view(source.card).zone, Zone::Battlefield);
        if let Some(enemy) = enemy {
            choose_reflexive_target(&mut game, source, Target::Card(enemy));
            let trigger = game.state.stack.last().unwrap();
            let subject = trigger.reflexive_subject.as_ref().unwrap();
            assert_eq!(subject.object, sacrificed);
            assert_eq!(subject.additional_objects, [game.object_ref(ally)]);
            settle(&mut game);
            assert_eq!(game.object_view(enemy).zone, Zone::Exile);
        } else {
            assert_eq!(game.state.pending, Pending::Priority);
            assert!(game.state.stack.is_empty());
        }
    }
}

#[test]
fn loyalty_reflexive_accepts_kindred_vampire_and_requires_actual_sacrifice() {
    struct Prevent;
    impl Drop for Prevent {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(None));
        }
    }

    let walker = named("Sorin the Mirthless");
    let kindred = named("Boggart Mischief");
    let _rules =
        fixture_rules::activate(&[(walker, &SACRIFICE_VAMPIRE), (kindred, &KINDRED_CHANGELING)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, walker, Zone::Hand);
    let vampire = spawn(&mut game, player, kindred, Zone::Battlefield);
    let opposing = spawn(&mut game, player.other(), kindred, Zone::Battlefield);
    let ordinary = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    assert!(game.has_subtype(vampire, "Vampire"));
    assert!(!game.is_creature(vampire));
    cast(&mut game, source, None);
    pass_pair(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 4);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if game
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::PayCosts { .. }))
    {
        pay(&mut game);
    }
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 5);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::EffectChoice { player });
    let exact = game.object_ref(vampire);
    let sacrifice = Action::Sacrifice { object: exact };
    for illegal in [source, opposing, ordinary] {
        let object = game.object_ref(illegal);
        assert!(!game.legal_actions().contains(&Action::Sacrifice { object }));
        reject(&mut game, Action::Sacrifice { object });
    }
    assert!(game.legal_actions().contains(&sacrifice));

    let mut prevented = game.clone();
    {
        let _prevent = Prevent;
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(Some(exact)));
        act(&mut prevented, sacrifice.clone());
    }
    assert_eq!(prevented.object_ref(vampire), exact);
    assert_eq!(prevented.object_view(vampire).zone, Zone::Battlefield);
    assert_eq!(prevented.state.pending, Pending::Priority);
    assert!(prevented.state.stack.is_empty());
    assert_eq!(prevented.state.players[player.index()].life, 20);
    assert_eq!(prevented.counter_count(source, CounterKind::Loyalty), 5);

    act(&mut game, sacrifice);
    assert_eq!(game.object_view(vampire).zone, Zone::Graveyard);
    let target = Target::Player(player.other());
    act(&mut game, Action::ChooseTarget { target });
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.kind, StackKind::TriggeredAbility { ability: 0 });
    assert_eq!(trigger.source.unwrap().object, game.object_ref(source));
    assert_eq!(trigger.targets[0].target, target);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert_eq!(game.state.players[player.other().index()].life, 17);
}

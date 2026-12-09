//! A poison threshold gates keyword grants to creatures with a live Toxic instance.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const GRANTOR: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledToxicCreatureKeywords {
            condition: StatValue::AtLeast {
                value: &StatValue::OpponentPoisonCounters,
                minimum: 3,
            },
            keywords: Keywords::LIFELINK,
        }],
    }],
    ..CardRules::EMPTY
};

const TOXIC: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::GrantToxic {
            subject: Subject::Targets,
            amount: 1,
            duration: AnimationDuration::EndOfTurn,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn toxic_keyword_grant_follows_later_grants_removal_and_live_poison() {
    let source = Card::from_name("Mazemind Tome").unwrap();
    let _rules = fixture_rules::activate(&[(source, &GRANTOR), (Card::Shock, &TOXIC)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        put(&mut game, player, "Mazemind Tome", Zone::Battlefield);
        let creature = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let toxin = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, toxin, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(game.object_view(creature).toxic, 1);
        assert!(!game.keywords(creature).contains(Keywords::LIFELINK));

        game.state.players[other.index()].poison_counters = 3;
        assert!(game.keywords(creature).contains(Keywords::LIFELINK));
        let aura = put(&mut game, player, "Witness Protection", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(game.object_view(creature).toxic, 0);
        assert!(!game.keywords(creature).contains(Keywords::LIFELINK));

        let second = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, second, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(game.object_view(creature).toxic, 1);
        assert!(game.keywords(creature).contains(Keywords::LIFELINK));
    }
}

const TOXIC_BEAR: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        toxic: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const NURSE: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    extras: &CardExtras {
        toxic: 2,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantToxicToOtherControlledToxicCreatures {
            amount: 1,
            duration: AnimationDuration::EndOfTurn,
        }],
        sorcery: false,
        cycling: false,
        once_per_turn: true,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

const fn creature_aura(power: i128, toughness: i128) -> AuraSpec {
    AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats { power, toughness },
            keywords: Keywords::NONE,
        },
    }
}
const MANTLE: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(creature_aura(2, 2)),
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(
            creature_aura(2, 2).bonus.stats,
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::AttachedCreatureHasToxic,
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantKeywords {
            subject: Subject::Attached,
            keywords: Keywords::HEXPROOF,
        }],
    }],
    ..CardRules::EMPTY
};
const CONVICTION: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(creature_aura(1, 1)),
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
            condition: StatValue::AtLeast {
                value: &StatValue::OpponentPoisonCounters,
                minimum: 3,
            },
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
                keywords: Keywords::FIRST_STRIKE,
            },
        }],
    }],
    ..CardRules::EMPTY
};

const ZEALOT: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[
            Instruction::IfTargetHasToxic { skip: 2 },
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 2,
            },
            Instruction::Skip(1),
            Instruction::Grow {
                subject: Subject::Targets,
                power: 1,
                toughness: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};

fn definition(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn plague_nurse_samples_its_resolution_cohort_and_limits_each_incarnation_per_turn() {
    let _rules = fixture_rules::activate(&[
        (definition("Hill Giant"), &NURSE),
        (definition("Bear Cub"), &TOXIC_BEAR),
    ]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let nurse = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let already = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let removed = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let granted = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let unqualified = put(&mut game, player, "Gigantosaurus", Zone::Battlefield);
        let foreign = put(&mut game, other, "Bear Cub", Zone::Battlefield);
        let nurse_ref = game.object_ref(nurse);
        let removed_ref = game.object_ref(removed);
        game.grant_toxic(&[already], nurse_ref, 2, AnimationDuration::EndOfTurn);
        let activate = Action::AnnounceActivate {
            card: nurse,
            ability: 0,
            counter_payment: Counters::default(),
        };
        act(&mut game, activate.clone());
        pay(&mut game);
        reject(&mut game, activate);

        game.remove_abilities_exact(
            &[removed_ref],
            nurse_ref,
            other,
            AnimationDuration::EndOfTurn,
        );
        game.grant_toxic(&[granted], nurse_ref, 1, AnimationDuration::EndOfTurn);
        let mut departed = game.clone();
        departed.move_object(nurse, Zone::Graveyard);
        settle(&mut game);
        settle(&mut departed);
        assert_eq!(game.object_view(nurse).toxic, 2);
        for branch in [&mut game, &mut departed] {
            assert_eq!(branch.object_view(already).toxic, 5);
            assert_eq!(branch.object_view(granted).toxic, 2);
            assert_eq!(branch.object_view(removed).toxic, 0);
            assert_eq!(branch.object_view(unqualified).toxic, 0);
            assert_eq!(branch.object_view(foreign).toxic, 2);
            branch.grant_toxic(&[unqualified], nurse_ref, 1, AnimationDuration::EndOfTurn);
            assert_eq!(branch.object_view(unqualified).toxic, 1);
            let late = put(branch, player, "Bear Cub", Zone::Battlefield);
            assert_eq!(branch.object_view(late).toxic, 2);
            branch.begin_step(Step::End);
            branch.give_priority();
            pass_pair(branch);
            assert_eq!(branch.object_view(already).toxic, 2);
            assert_eq!(branch.object_view(granted).toxic, 0);
        }
    }
}

#[test]
fn maze_mantle_checks_effective_toxic_on_entry_and_again_for_the_exact_attachment() {
    let _rules = fixture_rules::activate(&[
        (definition("Pacifism"), &MANTLE),
        (definition("Bear Cub"), &TOXIC_BEAR),
    ]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let bearer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let holder = put(&mut game, other, "Bear Cub", Zone::Battlefield);
        let plain = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
        let mantle = put(&mut game, player, "Pacifism", Zone::Hand);
        let bearer_ref = game.object_ref(bearer);
        let holder_ref = game.object_ref(holder);

        let mut plain_entry = game.clone();
        cast(&mut plain_entry, mantle, Some(Target::Card(plain)));
        pass_pair(&mut plain_entry);
        assert!(plain_entry.state.stack.is_empty());
        assert_eq!(plain_entry.object_view(plain).power, 4);
        plain_entry.grant_toxic(&[plain], bearer_ref, 1, AnimationDuration::EndOfTurn);
        assert!(!plain_entry.keywords(plain).contains(Keywords::HEXPROOF));

        cast(&mut game, mantle, Some(Target::Card(bearer)));
        pass_pair(&mut game);
        assert_eq!(game.object_view(bearer).power, 4);
        assert_eq!(game.state.stack.len(), 1);
        assert!(game.state.stack[0].targets.is_empty());
        let aura_ref = game.object_ref(mantle);
        let mut blanked = game.clone();
        blanked.remove_abilities_exact(
            &[bearer_ref],
            aura_ref,
            other,
            AnimationDuration::EndOfTurn,
        );
        settle(&mut blanked);
        assert!(!blanked.keywords(bearer).contains(Keywords::HEXPROOF));
        assert_eq!(blanked.object_view(bearer).power, 4);

        // The last known source attachment is the later bearer, which remains live.
        game.state.objects[mantle as usize].attached_to = Some(holder_ref);
        let mut departed = game.clone();
        departed.move_object(mantle, Zone::Graveyard);
        settle(&mut departed);
        assert!(departed.keywords(holder).contains(Keywords::HEXPROOF));
        assert!(!departed.keywords(bearer).contains(Keywords::HEXPROOF));
        assert_eq!(departed.object_view(holder).power, 2);
        departed.begin_step(Step::End);
        departed.give_priority();
        pass_pair(&mut departed);
        assert!(!departed.keywords(holder).contains(Keywords::HEXPROOF));

        game.move_object(holder, Zone::Exile);
        game.move_object(holder, Zone::Battlefield);
        assert_ne!(game.object_ref(holder), holder_ref);
        settle(&mut game);
        assert!(!game.keywords(holder).contains(Keywords::HEXPROOF));
        assert!(!game.keywords(bearer).contains(Keywords::HEXPROOF));
    }
}

#[test]
fn zealots_conviction_uses_the_live_aura_controllers_opponent_for_both_bonuses() {
    let _rules = fixture_rules::activate(&[(definition("Pacifism"), &CONVICTION)]);
    for caster in [Player::P0, Player::P1] {
        let active = caster.other();
        let mut game = scenario(active);
        let bearer = put(&mut game, active, "Grizzly Bears", Zone::Battlefield);
        let aura = put(&mut game, caster, "Pacifism", Zone::Hand);
        game.state.step = Step::Blockers;
        act(&mut game, Action::Pass);
        cast(&mut game, aura, Some(Target::Card(bearer)));
        settle(&mut game);
        let aura_ref = game.object_ref(aura);
        let check = |g: &Game, corrupted| {
            assert_eq!(g.object_view(bearer).power, if corrupted { 4 } else { 3 });
            assert_eq!(g.object_view(bearer).toughness, 3);
            assert_eq!(
                g.keywords(bearer).contains(Keywords::FIRST_STRIKE),
                corrupted
            );
        };
        game.state.players[caster.index()].poison_counters = 3;
        game.state.players[active.index()].poison_counters = 2;
        check(&game, false);
        game.state.players[active.index()].poison_counters = 3;
        check(&game, true);
        game.state.players[active.index()].poison_counters = 2;
        game.record_control(aura_ref, active, None);
        assert_eq!(game.object_view(bearer).controller, active);
        check(&game, true);
        game.state.players[caster.index()].poison_counters = 2;
        check(&game, false);
    }
}

#[test]
fn porcelain_zealot_checks_toxic_only_on_resolution_for_the_surviving_target() {
    let _rules = fixture_rules::activate(&[(definition("Hill Giant"), &ZEALOT)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let zealot = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let bearer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let foreign = put(&mut game, other, "Bear Cub", Zone::Battlefield);
        let zealot_ref = game.object_ref(zealot);
        let bearer_ref = game.object_ref(bearer);
        pass_pair(&mut game);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(foreign),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(bearer),
            },
        );
        let mut plain = game.clone();
        settle(&mut plain);
        assert_eq!(plain.object_view(bearer).power, 3);
        assert_eq!(plain.object_view(bearer).toughness, 3);

        game.grant_toxic(&[bearer], zealot_ref, 1, AnimationDuration::EndOfTurn);
        let mut stolen = game.clone();
        stolen.record_control(bearer_ref, other, None);
        settle(&mut stolen);
        assert_eq!(stolen.object_view(bearer).power, 2);

        settle(&mut game);
        assert_eq!(game.object_view(bearer).power, 4);
        assert_eq!(game.object_view(bearer).toughness, 4);
    }
}

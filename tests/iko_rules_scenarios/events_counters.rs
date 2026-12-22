//! Printed entry choices, placement actors and exact mixed inventories.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::{cards::*, engine::*};

const MODES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(&[
            "Flight", "Combat", "Survival",
        ])),
        entry_mode_counters: &[
            &[CounterKind::Flying],
            &[CounterKind::FirstStrike, CounterKind::Deathtouch],
            &[CounterKind::Hexproof, CounterKind::Lifelink],
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const FILTER: BattlefieldFilter = BattlefieldFilter {
    kinds: 1,
    relation: 0,
    nonland: false,
    tapped: None,
    without: Keywords::NONE,
    subtype: None,
    max_mana: u32::MAX,
};
const COPY: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[FILTER],
            optional: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const RANDOM_KINDS: &[CounterKind] = &[
    CounterKind::Flying,
    CounterKind::FirstStrike,
    CounterKind::Deathtouch,
    CounterKind::Hexproof,
    CounterKind::Lifelink,
    CounterKind::Menace,
    CounterKind::Reach,
    CounterKind::Trample,
    CounterKind::Vigilance,
    CounterKind::PlusOne,
];
const RANDOM: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutRandomMissingCounter(RANDOM_KINDS)],
    }],
    ..CardRules::EMPTY
};
const TARGET_PLACES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::CounterDistribution {
                kind: CounterKind::Deathtouch,
                filter: FILTER,
            },
            players: PlayerSet::Targeted,
            filter: SacrificeFilter {
                kinds: 0,
                keywords: Keywords::NONE,
                source_only: false,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 1,
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
const DOUBLE: ReplacementSpec =
    ReplacementSpec::ControlledCreatureCountersPlacedByController { factor: 2 };
const DOUBLE_BY_PLACER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DOUBLE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const CANNOT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CounterProhibition(1)],
    }],
    ..CardRules::EMPTY
};
const REMEMBER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                kinds: 1,
                relation: CastRelation::You,
                counters: DepartureCounters::Any,
                ..DepartureRule::ANY
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::PutEventCounters {
                subject: Subject::Source,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::You,
                guard: StepGuard::SourceHasCounters,
            },
            targets: one(TargetRule::Creature),
            program: &[
                Instruction::May { skip: 1 },
                Instruction::MoveAllCountersFromSource,
            ],
        },
    ],
    ..CardRules::EMPTY
};
const BOUNTY: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::OpponentControlsNoCounter(CounterKind::Bounty),
            },
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1 | 64,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::Bounty,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                relation: CastRelation::Opponent,
                counters: DepartureCounters::Kind(CounterKind::Bounty),
                destinations: &[Zone::Graveyard],
                ..DepartureRule::ANY
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
        },
    ],
    ..CardRules::EMPTY
};
const ATTACK: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::SourceKeyword {
                    keyword: Keywords::FIRST_STRIKE,
                    present: false,
                },
                event: &TriggerCondition::SelfAttacks,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::FirstStrike,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::SourceKeyword {
                    keyword: Keywords::FIRST_STRIKE,
                    present: true,
                },
                event: &TriggerCondition::SelfAttacks,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::DOUBLE_STRIKE,
            }],
        },
    ],
    ..CardRules::EMPTY
};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn aim(g: &mut Game, id: CardId) {
    if matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    if g.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(id),
    }) {
        act(
            g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    assert_eq!(g.state.stack.len(), 1);
}

fn mode(index: u16) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::NamedMode(index),
    }
}

#[test]
fn mandatory_entry_bundles_are_replaced_before_arrival_in_actual_and_projected_worlds() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MODES), (Card::HillGiant, &COPY)]);
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Doubling Season", Zone::Battlefield);
    let id = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let goal = FundingGoal {
        actor: p,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let snapshot = g.snapshot();
    let mut projected = Vec::new();
    for index in 0..3 {
        FundingState::from_game(&g, &goal).after_entries(
            vec![g.entry_move(id, Zone::Battlefield, false)],
            &[mode(index)],
            &mut |world| {
                let value = world.entry_value(world.reference(id)).unwrap();
                let counters = world.counter_amounts(id).to_owned();
                projected.push((value, counters));
                false
            },
        );
    }
    assert_eq!(projected.len(), 3);
    assert_eq!(g.snapshot(), snapshot);
    cast(&mut g, id, None);
    passes(&mut g);
    reject(&mut g, mode(3));
    let saved = g.snapshot();
    for (index, (kinds, keywords)) in [
        (Counters::of(CounterKind::Flying, 2), Keywords::FLYING),
        (
            Counters::of(CounterKind::FirstStrike, 2).with(CounterKind::Deathtouch, 2),
            Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH),
        ),
        (
            Counters::of(CounterKind::Hexproof, 2).with(CounterKind::Lifelink, 2),
            Keywords::HEXPROOF.union(Keywords::LIFELINK),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        g.restore(&saved).unwrap();
        let index = index as u16;
        assert!(projected.contains(&(EntryChoiceValue::NamedMode(index), kinds.clone())));
        let mut sibling = g.clone();
        let action = g
            .legal_actions()
            .iter()
            .position(|a| *a == mode(index))
            .unwrap();
        sibling.apply_index(p, g.revision(), action).unwrap();
        act(&mut g, mode(index));
        assert_eq!(g.snapshot(), sibling.snapshot());
        settle(&mut g);
        assert_eq!(g.object_view(id).counters, kinds);
        assert!(g.object_view(id).keywords.contains(keywords));
    }
    let copy = put(&mut g, p, "Hill Giant", Zone::Hand);
    cast(&mut g, copy, None);
    passes(&mut g);
    let object = g.object_ref(id);
    act(
        &mut g,
        Action::ChooseEntryCopy {
            object: Some(object),
        },
    );
    act(&mut g, mode(0));
    settle(&mut g);
    assert_eq!(
        g.object_view(copy).counters,
        Counters::of(CounterKind::Flying, 2)
    );
    assert_eq!(g.counter_count(id, CounterKind::Hexproof), 2);
}

#[test]
fn counter_distribution_uses_the_choosing_targeted_players_placement_replacements() {
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &TARGET_PLACES),
        (
            Card::from_name("Impact Tremors").unwrap(),
            &DOUBLE_BY_PLACER,
        ),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        put(&mut g, p.other(), "Impact Tremors", Zone::Battlefield);
        let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        g.add_counter(other, CounterKind::Hexproof, 1);
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, spell, Some(Target::Player(p.other())));
        passes(&mut g);
        assert_eq!(g.actor(), Some(p.other()));
        let own = g.object_ref(own);
        reject(&mut g, Action::ChooseEffectObject { object: own });
        let object = g.object_ref(other);
        act(&mut g, Action::ChooseEffectObject { object });
        settle(&mut g);
        assert_eq!(g.counter_count(other, CounterKind::Deathtouch), 2);
        assert!(
            g.observe(p)
                .counter_placement_history
                .iter()
                .any(|row| row.object == object && row.placed_by == p.other())
        );
    }
}

#[test]
fn random_kind_uses_only_missing_counters_and_replays_from_the_owned_snapshot() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RANDOM)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.add_counter(id, CounterKind::Foreshadow, 2);
    passes(&mut g);
    let saved = g.snapshot();
    let mut other = g.clone();
    settle(&mut g);
    assert_eq!(g.object_view(id).counters.total(), 3);
    settle(&mut other);
    assert_eq!(g.snapshot(), other.snapshot());
    other.restore(&saved).unwrap();
    settle(&mut other);
    assert_eq!(g.snapshot(), other.snapshot());
    other.restore(&saved).unwrap();
    let mut stale = other.clone();
    stale.move_object(id, Zone::Exile);
    stale.move_object(id, Zone::Battlefield);
    settle(&mut stale);
    assert!(stale.object_view(id).counters.is_empty());
    for &kind in &RANDOM_KINDS[1..] {
        other.add_counter(id, kind, 1);
    }
    let mut all = other.clone();
    all.add_counter(id, CounterKind::Flying, 1);
    settle(&mut all);
    settle(&mut other);
    assert_eq!(other.counter_count(id, CounterKind::Flying), 1);
    assert_eq!(other.object_view(id).counters, all.object_view(id).counters);
    assert_eq!(all.object_view(id).counters.total(), 12);
}

#[test]
fn departure_keeps_every_kind_and_moving_counters_pays_only_successful_original_amounts() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Impact Tremors").unwrap(), &REMEMBER),
        (Card::from_name("Anthem of Champions").unwrap(), &CANNOT),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Impact Tremors", Zone::Battlefield);
    let marked = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let recipient = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.add_counter(marked, CounterKind::PlusOne, 2);
    g.add_counter(marked, CounterKind::Flying, 1);
    g.add_counter(marked, CounterKind::Foreshadow, 3);
    let inventory = g.object_view(marked).counters;
    let bounce = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, bounce, Some(Target::Card(marked)));
    settle(&mut g);
    assert_eq!(g.object_view(source).counters, inventory);
    assert_eq!(g.object_view(marked).zone, Zone::Hand);
    passes(&mut g);
    aim(&mut g, recipient);
    let mut stale = g.clone();
    stale.move_object(source, Zone::Exile);
    stale.move_object(source, Zone::Battlefield);
    settle(&mut stale);
    assert!(stale.object_view(recipient).counters.is_empty());
    passes(&mut g);
    let mut denied = g.clone();
    put(&mut denied, p, "Anthem of Champions", Zone::Battlefield);
    act(&mut denied, Action::ChooseOptional { accept: true });
    assert_eq!(denied.object_view(source).counters, inventory);
    assert!(denied.object_view(recipient).counters.is_empty());
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.object_view(source).counters, inventory);
    put(&mut g, p.other(), "Doubling Season", Zone::Battlefield);
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert!(g.object_view(source).counters.is_empty());
    let transferred = g.object_view(recipient).counters;
    assert_eq!(transferred.plus_one, 4);
    assert_eq!(transferred.get(CounterKind::Flying), 2);
    assert_eq!(transferred.get(CounterKind::Foreshadow), 6);
}

#[test]
fn own_bounty_is_ignored_but_an_opposing_one_stops_the_upkeep_placement() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BOUNTY)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    g.add_counter(source, CounterKind::Bounty, 1);
    let mut denied = g.clone();
    denied.add_counter(land, CounterKind::Bounty, 1);
    denied.begin_step(Step::Upkeep);
    denied.prepare_triggers();
    assert!(denied.state.stack.is_empty() && denied.state.pending_triggers.is_empty());
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    aim(&mut g, foe);
    let mut late = g.clone();
    late.add_counter(land, CounterKind::Bounty, 1);
    settle(&mut late);
    assert_eq!(late.counter_count(foe, CounterKind::Bounty), 0);
    settle(&mut g);
    assert_eq!(g.counter_count(foe, CounterKind::Bounty), 1);
    g.move_object(foe, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 23);
}

#[test]
fn attack_guards_recheck_first_strike_without_changing_trigger_paths() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ATTACK)]);
    let p = Player::P0;
    for first in [false, true] {
        let mut g = scenario(p);
        let id = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        if first {
            g.add_counter(id, CounterKind::FirstStrike, 1);
        }
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        act(&mut g, Action::Attack { card: id });
        act(&mut g, Action::FinishAttackers);
        assert_eq!(g.state.stack.len(), 1);
        let mut changed = g.clone();
        if first {
            changed.pay_counters(id, &Counters::of(CounterKind::FirstStrike, 1));
        } else {
            changed.add_counter(id, CounterKind::FirstStrike, 1);
        }
        settle(&mut changed);
        assert_eq!(
            changed.counter_count(id, CounterKind::FirstStrike),
            u64::from(!first)
        );
        assert!(
            !changed
                .object_view(id)
                .keywords
                .contains(Keywords::DOUBLE_STRIKE)
        );
        settle(&mut g);
        assert_eq!(g.counter_count(id, CounterKind::FirstStrike), 1);
        assert_eq!(
            g.object_view(id).keywords.contains(Keywords::DOUBLE_STRIKE),
            first
        );
    }
}

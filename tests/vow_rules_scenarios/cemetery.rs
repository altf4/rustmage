use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const DISCOUNT: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::SharedTypesWithLinkedExile,
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LookAtLibraryTop],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CastFromLibraryTopSharingLinkedTypeOnceEachTurn],
        },
        StaticAbilityGroup {
            line: 3,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(0, DISCOUNT)],
        },
    ],
    extras: &CardExtras {
        cost_reductions: &[DISCOUNT],
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileCardFromAnyGraveyardRemember,
                    players: PlayerSet::Controller,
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
                },
                Instruction::LinkRememberedExiledCards,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCastOrLandPlayedSharingLinkedType(CastRelation::Any),
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseLife(PlayerSet::EventPlayer, 2)],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn linked_land_play_rechecks_the_exile_and_tracks_the_player_and_last_known_land() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROVIDER)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let provider = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
    let grave = put(&mut g, p.other(), "Island", Zone::Graveyard);
    let hand = put(&mut g, p, "Mountain", Zone::Hand);
    cast(&mut g, provider, None);
    for _ in 0..4 {
        if g.state.pending != Pending::Priority {
            break;
        }
        act(&mut g, Action::Pass);
    }
    let card = g.object_ref(grave);
    let bad = g.object_ref(hand);
    reject(&mut g, Action::SelectResolutionExile { object: bad });
    act(&mut g, Action::SelectResolutionExile { object: card });
    settle(&mut g);
    assert_eq!(g.object_view(grave).zone, Zone::Exile);
    act(&mut g, Action::PlayLand { card: hand });
    assert_eq!(g.state.stack.len(), 1);
    let saved = g.snapshot();
    g.move_object(grave, Zone::Hand);
    g.move_object(grave, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 20);
    g.restore(&saved).unwrap();
    g.move_object(provider, Zone::Graveyard);
    g.move_object(hand, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 18);
}

#[test]
fn linked_card_types_are_counted_once_and_filter_privately_selected_spell_faces() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROVIDER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut g, p.other(), "Iron Apprentice", Zone::Exile);
    let duplicate = put(&mut g, p, "Iron Apprentice", Zone::Exile);
    let top = put(&mut g, p, "Frolicking Familiar", Zone::Library);
    let golem = put(&mut g, p, "Meteor Golem", Zone::Hand);
    let source = g.object_ref(source);
    g.link_exile_to_ability(source, None, g.object_ref(first));
    g.link_exile_to_ability(source, None, g.object_ref(duplicate));
    assert_eq!(
        g.observe(p).known_library_top[p.index()].unwrap().object,
        g.object_ref(top)
    );
    assert!(g.observe(p.other()).known_library_top[p.index()].is_none());
    let faces: Vec<_> = g
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::AnnounceLibraryTop { object, face, .. } if object == g.object_ref(top) => {
                Some(face)
            }
            _ => None,
        })
        .collect();
    assert_eq!(faces, vec![CastFace::Normal]);
    let can_cast = |g: &Game| {
        g.legal_actions().iter().any(|a|
        matches!(a, Action::Cast { card, .. } | Action::AnnounceCast {card} if *card == golem))
    };
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
    assert!(!can_cast(&g));
    g.state.players[p.index()].mana[5] = 5;
    assert!(can_cast(&g));
    cast(&mut g, golem, None);
    assert_eq!(g.state.stack.len(), 2);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.state.players[p.index()].life, 18);
}

const OTHER_GRAVE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileCardFromAnyGraveyardRemember,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        kinds: 0,
                        keywords: Keywords::NONE,
                        source_only: false,
                        nonland: false,
                        other: true,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                    amount: 1,
                    optional_skip: None,
                },
                Instruction::ReflexiveForChosenGraveyardExile { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::Modal(&[
                SpellMode {
                    text: "Remove counters.",
                    targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
                    program: &[Instruction::RemoveTargetCountersEqualToReflexiveValue],
                },
                SpellMode {
                    text: "Give a creature -X/-X.",
                    targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
                    program: &[Instruction::GrowScaled {
                        subject: Subject::Targets,
                        amount: AmountValue::ReflexiveTargetLimit,
                        power: -1,
                        toughness: -1,
                    }],
                },
            ])],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn death_excludes_its_own_graveyard_arrival_and_requires_the_exact_number_of_counters() {
    let p = Player::P1;
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OTHER_GRAVE)]);
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let grave = put(&mut g, p.other(), "Goblin Piker", Zone::Graveyard);
    let creature = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.add_counter(creature, CounterKind::Shield, 1);
    g.add_counter(creature, CounterKind::PlusOne, 2);
    g.move_object(source, Zone::Graveyard);
    g.prepare_triggers();
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let own = g.object_ref(source);
    reject(&mut g, Action::SelectResolutionExile { object: own });
    let exiled = g.object_ref(grave);
    act(&mut g, Action::SelectResolutionExile { object: exiled });
    let branch = g.snapshot();
    for mode in 0..2 {
        g.restore(&branch).unwrap();
        act(&mut g, Action::ChooseMode { mode });
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(creature),
            },
        );
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        g.move_object(grave, Zone::Hand);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        if mode == 1 {
            assert_eq!(
                g.stats(creature),
                Stats {
                    power: 3,
                    toughness: 3
                }
            );
            continue;
        }
        let domain = g.counter_removal_domain().unwrap();
        assert_eq!((domain.minimum, domain.maximum), (2, Some(2)));
        reject(&mut g, Action::FinishTargetCounterRemoval);
        reject(
            &mut g,
            Action::ChooseCounterRemoval {
                counters: Counters::of(CounterKind::PlusOne, 1),
            },
        );
        act(
            &mut g,
            Action::SelectTargetCounter {
                counter: CounterKind::Shield,
            },
        );
        reject(&mut g, Action::FinishTargetCounterRemoval);
        act(
            &mut g,
            Action::SelectTargetCounter {
                counter: CounterKind::PlusOne,
            },
        );
        act(&mut g, Action::FinishTargetCounterRemoval);
        assert_eq!(g.counter_count(creature, CounterKind::Shield), 0);
        assert_eq!(g.counter_count(creature, CounterKind::PlusOne), 1);
    }
}

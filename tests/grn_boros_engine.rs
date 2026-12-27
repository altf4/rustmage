//! Shared gameplay routes used by the GRN Boros cards.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const P: Player = Player::P0;
const ANGEL: Card = Card::from_catalogue_id(5569);
const FOOD: Card = Card::from_catalogue_id(5246);
const SPIRIT: Card = Card::from_catalogue_id(5326);

const REPLACE_CREATURE: ReplacementSpec = ReplacementSpec::ReplaceCreatureTokens(ANGEL);
const REPLACE_CREATURE_RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REPLACE_CREATURE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[REPLACE_CREATURE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const MIXED_TOKENS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokenBatch(&[
            TokenGroupView {
                token: SPIRIT,
                amount: 2,
                tapped: true,
            },
            TokenGroupView {
                token: FOOD,
                amount: 1,
                tapped: false,
            },
        ])],
    ),
    ..CardRules::EMPTY
};
const FIXED_CREATURE_TOKENS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: SPIRIT,
            amount: 1,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};

fn definition(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn tokens(game: &Game, player: Player) -> Vec<ObjectView> {
    game.state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| {
            object.zone == Zone::Battlefield && object.is_token() && object.controller == player
        })
        .map(|(id, _)| game.object_view(id as CardId))
        .collect()
}

#[test]
fn creature_substitution_keeps_mixed_batch_counts_and_tap_instructions() {
    let provider = definition("Grizzly Bears");
    let _rules = fixture_rules::activate(&[
        (provider, &REPLACE_CREATURE_RULES),
        (definition("Opt"), &MIXED_TOKENS),
        (definition("Shock"), &FIXED_CREATURE_TOKENS),
    ]);
    let mut game = scenario(P);
    let provider = spawn(&mut game, P.other(), provider, Zone::Battlefield);
    let spell = put(&mut game, P, "Opt", Zone::Hand);
    cast(&mut game, spell, None);

    let mut opposing = game.clone();
    settle(&mut opposing);
    let originals = tokens(&opposing, P);
    assert_eq!(
        originals
            .iter()
            .filter(|token| token.card == SPIRIT)
            .count(),
        2
    );
    assert_eq!(
        originals.iter().filter(|token| token.card == FOOD).count(),
        1
    );

    game.record_control(game.object_ref(provider), P, None);
    settle(&mut game);
    let replaced = tokens(&game, P);
    assert_eq!(replaced.len(), 3);
    assert_eq!(
        replaced
            .iter()
            .filter(|token| token.card == FOOD && !token.tapped)
            .count(),
        1
    );
    let angels = replaced
        .iter()
        .filter(|token| token.card == ANGEL)
        .collect::<Vec<_>>();
    assert_eq!(angels.len(), 2);
    for angel in angels {
        assert_eq!((angel.power, angel.toughness), (4, 4));
        assert!(angel.tapped);
        assert!(
            angel
                .keywords
                .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
        );
    }

    let spell = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    let all_tokens = tokens(&game, P);
    assert_eq!(all_tokens.len(), 4);
    assert!(
        all_tokens
            .iter()
            .any(|token| token.card == ANGEL && !token.tapped)
    );
}

const HAND_PLAY_RESTRICTION: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LookAtLibraryTop],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::PlayLandFromLibraryTop,
                StaticAbilityFragment::CastFromLibraryTop(CastFilter::Any),
            ],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ControllerHandPlayProhibited],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn hand_play_restriction_follows_live_controller_and_preserves_top_library_routes() {
    let bear = definition("Grizzly Bears");
    let _rules = fixture_rules::activate(&[(bear, &HAND_PLAY_RESTRICTION)]);
    let mut game = scenario(P);
    let provider = spawn(&mut game, P.other(), bear, Zone::Battlefield);
    let land = put(&mut game, P, "Island", Zone::Hand);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    let adventure = put(&mut game, P, "Questing Druid", Zone::Hand);
    let split = put(&mut game, P, "Cease // Desist", Zone::Hand);
    let graveyard_card = put(&mut game, P.other(), "Forest", Zone::Graveyard);
    let top_spell = put(&mut game, P, "Opt", Zone::Library);
    let top_land = put(&mut game, P, "Forest", Zone::Library);
    let opposing_top = put(&mut game, P.other(), "Opt", Zone::Library);
    let actions = [
        Action::PlayLand { card: land },
        Action::AnnounceCast { card: shock },
        Action::AnnounceAdventure { card: adventure },
        Action::AnnounceSplit {
            card: split,
            half: SplitHalf::Left,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    ];
    for action in &actions {
        assert!(game.legal_actions().contains(action), "{action:?}");
    }

    game.record_control(game.object_ref(provider), P, None);
    for action in &actions {
        reject(&mut game, action.clone());
    }
    assert!(game.spell_origin_prohibited(P, shock, definition("Shock")));
    assert!(game.observe(P).known_library_top[P.index()].is_some());
    assert!(game.observe(P.other()).known_library_top[P.index()].is_none());
    act(&mut game, Action::PlayLand { card: top_land });
    reject(&mut game, Action::AnnounceCast { card: opposing_top });
    for owner in [P, P.other()] {
        let mut branch = game.clone();
        let card = if owner == P {
            top_spell
        } else {
            branch.state.players[P.index()].opposing_library_top_play = true;
            opposing_top
        };
        announce(&mut branch, card, &[]);
        let cast = branch.state.stack.last().unwrap();
        assert_eq!(cast.controller, P);
        assert_eq!(cast.cast.unwrap().origin, Zone::Library);
        assert_eq!(cast.source().unwrap().id, card);
        assert_eq!(branch.object_view(card).owner, owner);
    }

    game.record_control(game.object_ref(provider), P.other(), None);
    let legal = game.legal_actions();
    for action in &actions[1..] {
        assert!(legal.contains(action), "{action:?}");
    }
    assert!(!game.spell_origin_prohibited(P, shock, definition("Shock")));
    assert!(game.observe(P).known_library_top[P.index()].is_none());
    assert_eq!(game.object_view(graveyard_card).zone, Zone::Graveyard);
}

const EXTRA_TURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrantCreaturesForIncarnation {
                filter: CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                keywords: Keywords::INDESTRUCTIBLE,
            },
            Instruction::ExtraTurnWithEndTrigger(0),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseGame(PlayerSet::Controller)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn extra_turn_callback_preserves_prevention_and_grants_to_the_resolved_creature_cohort() {
    let opt = definition("Opt");
    let _rules = fixture_rules::activate(&[(opt, &EXTRA_TURN)]);
    let mut game = scenario(P);
    let survivor = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let returning = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = spawn(&mut game, P, opt, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);

    assert!(game.keywords(survivor).contains(Keywords::INDESTRUCTIBLE));
    assert!(game.keywords(returning).contains(Keywords::INDESTRUCTIBLE));
    assert!(!game.keywords(enemy).contains(Keywords::INDESTRUCTIBLE));
    let late = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    assert!(!game.keywords(late).contains(Keywords::INDESTRUCTIBLE));
    let exact = game.object_ref(returning);
    game.move_object(returning, Zone::Exile);
    game.move_object(returning, Zone::Battlefield);
    assert_ne!(game.object_ref(returning), exact);
    assert!(!game.keywords(returning).contains(Keywords::INDESTRUCTIBLE));

    game.state.step = Step::End;
    game.give_priority();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.active, P);
    assert_eq!(game.outcome(), None);
    assert!(!game.observe(P).damage_prevention_prohibited);
    assert!(game.keywords(survivor).contains(Keywords::INDESTRUCTIBLE));

    game.state.step = Step::Main2;
    game.give_priority();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    settle(&mut game);
    assert_eq!(game.outcome(), Some(Outcome::Winner(P.other())));
}

const CREATURE_TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
}));

const BLOCK_PROHIBITION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ProhibitBlocksWithKeywordsThisTurn(
            Keywords::DEFENDER,
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn blocking_prohibition_uses_current_abilities_until_cleanup() {
    let opt = definition("Opt");
    let _rules = fixture_rules::activate(&[(opt, &BLOCK_PROHIBITION)]);
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let first = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    game.state.objects[first as usize].gained_keywords = Keywords::DEFENDER;
    assert!(game.can_block_pair(first, attacker));
    let spell = spawn(&mut game, P, opt, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);

    let second = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    assert!(!game.can_block_pair(first, attacker));
    assert!(game.can_block_pair(second, attacker));
    game.state.objects[first as usize].gained_keywords = Keywords::NONE;
    game.state.objects[second as usize].gained_keywords = Keywords::DEFENDER;
    assert!(game.can_block_pair(first, attacker));
    assert!(!game.can_block_pair(second, attacker));
    assert_eq!(
        game.observe(P).blocker_keywords_prohibited_this_turn,
        Some(Keywords::DEFENDER)
    );

    game.state.step = Step::End;
    game.give_priority();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.observe(P).blocker_keywords_prohibited_this_turn, None);
}

const GOBLIN: Card = Card::from_catalogue_id(5324);
const BEGIN_COMBAT_TOKENS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensWithKeywordsAttackThisCombat {
            token: GOBLIN,
            amount: 1,
            keywords: Keywords::HASTE,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn replaced_begin_combat_tokens_get_haste_and_must_attack_after_the_source_leaves() {
    let piker = definition("Goblin Piker");
    let bear = definition("Grizzly Bears");
    let _rules = fixture_rules::activate(&[
        (piker, &BEGIN_COMBAT_TOKENS),
        (bear, &REPLACE_CREATURE_RULES),
    ]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, piker, Zone::Battlefield);
    spawn(&mut game, P, bear, Zone::Battlefield);
    game.create_tokens(P, FOOD, 1, false);

    game.begin_step(Step::BeginCombat);
    game.give_priority();
    act(&mut game, Action::Pass);
    game.move_object(source, Zone::Graveyard);
    settle(&mut game);

    let created = tokens(&game, P);
    let angel = created.iter().find(|token| token.card == ANGEL).unwrap();
    let food = created.iter().find(|token| token.card == FOOD).unwrap();
    assert!(angel.summoning_sick);
    assert!(angel.keywords.contains(Keywords::HASTE));
    assert!(!food.keywords.contains(Keywords::HASTE));
    assert_eq!(game.observe(P).must_attack_this_combat, [angel.reference]);

    while game.state.pending != Pending::Attackers {
        act(&mut game, Action::Pass);
    }
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: angel.id });
    act(&mut game, Action::FinishAttackers);
}

const COLOR_CHECK: CardRules = CardRules {
    effect: Effect::Spell(
        CREATURE_TARGET,
        &[
            Instruction::IfSubjectColor {
                subject: Subject::Targets,
                color: ChoiceColor::Red,
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            },
            Instruction::IfSubjectColor {
                subject: Subject::Targets,
                color: ChoiceColor::White,
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::VIGILANCE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
const CHANGE_COLOR: CardRules = CardRules {
    effect: Effect::Spell(
        CREATURE_TARGET,
        &[Instruction::SetColors {
            subject: Subject::Targets,
            colors: ColorValue::Fixed(
                (1 << ChoiceColor::Red.index()) | (1 << ChoiceColor::White.index()),
            ),
            duration: AnimationDuration::EndOfTurn,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn conditional_grants_use_both_colors_at_resolution() {
    let opt = definition("Opt");
    let shock = definition("Shock");
    let _rules = fixture_rules::activate(&[(opt, &COLOR_CHECK), (shock, &CHANGE_COLOR)]);
    let mut game = scenario(P);
    let target = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = spawn(&mut game, P, opt, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));

    let granted = Keywords::TRAMPLE.union(Keywords::VIGILANCE);
    let mut unchanged = game.clone();
    settle(&mut unchanged);
    assert!(!unchanged.keywords(target).intersects(granted));

    let spell = spawn(&mut game, P, shock, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    settle(&mut game);
    assert!(game.keywords(target).contains(granted));
}

const REPLACE_ARTIFACT: ReplacementSpec = ReplacementSpec::ReplaceArtifactTokens(SPIRIT);
const REPLACE_ARTIFACT_RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REPLACE_ARTIFACT)],
    }],
    extras: &CardExtras {
        replacement_effects: &[REPLACE_ARTIFACT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn token_replacement_order_rechecks_changed_types_and_survives_owned_restore() {
    let bear = definition("Grizzly Bears");
    let bow = definition("Short Bow");
    let opt = definition("Opt");
    let _rules = fixture_rules::activate(&[
        (bear, &REPLACE_CREATURE_RULES),
        (bow, &REPLACE_ARTIFACT_RULES),
        (opt, &MIXED_TOKENS),
    ]);
    let mut game = scenario(P);
    let creature_provider = spawn(&mut game, P, bear, Zone::Battlefield);
    let artifact_provider = spawn(&mut game, P, bow, Zone::Battlefield);
    let spell = spawn(&mut game, P, opt, Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    let creature_first = Action::ChooseReplacement {
        source: game.object_ref(creature_provider),
        ability: 0,
    };
    let artifact_first = Action::ChooseReplacement {
        source: game.object_ref(artifact_provider),
        ability: 0,
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == artifact_first)
        .unwrap();
    let checkpoint = game.snapshot();
    let mut fork = game.clone();
    let revision = fork.revision();
    fork.apply_index(P, revision, index).unwrap();
    act(&mut game, artifact_first);
    settle(&mut fork);
    settle(&mut game);
    assert_eq!(fork.snapshot(), game.snapshot());

    let created = tokens(&game, P);
    assert_eq!(created.len(), 3);
    assert!(created.iter().all(|token| token.card == ANGEL));
    assert_eq!(created.iter().filter(|token| token.tapped).count(), 2);

    fork.restore(&checkpoint).unwrap();
    act(&mut fork, creature_first);
    settle(&mut fork);
    let created = tokens(&fork, P);
    assert_eq!(created.len(), 3);
    assert_eq!(
        created.iter().filter(|token| token.card == ANGEL).count(),
        2
    );
    assert!(
        created
            .iter()
            .any(|token| token.card == SPIRIT && !token.tapped)
    );
}

const DESTROY_LIVE_TOUGHNESS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DestroyCreaturesWithToughnessAtLeast(4)],
    ),
    ..CardRules::EMPTY
};
const INDESTRUCTIBLE_THRESHOLD: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::INDESTRUCTIBLE,
    ..CardRules::EMPTY
};

#[test]
fn a_minimum_toughness_sweep_samples_the_live_creatures_on_both_sides() {
    let spell = Card::from_name("Opt").unwrap();
    let survivor = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[
        (spell, &DESTROY_LIVE_TOUGHNESS),
        (survivor, &INDESTRUCTIBLE_THRESHOLD),
    ]);
    let mut game = scenario(P);
    let ours = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut game, P.other(), "Wall of Runes", Zone::Battlefield);
    let below = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    let indestructible = spawn(&mut game, P, survivor, Zone::Battlefield);
    let source = spawn(&mut game, P, spell, Zone::Hand);
    cast(&mut game, source, None);
    game.add_counter(ours, CounterKind::PlusOne, 2);
    settle(&mut game);
    assert_eq!(game.object_view(ours).zone, Zone::Graveyard);
    assert_eq!(game.object_view(theirs).zone, Zone::Graveyard);
    assert_eq!(game.object_view(below).zone, Zone::Battlefield);
    assert_eq!(game.object_view(indestructible).zone, Zone::Battlefield);
}

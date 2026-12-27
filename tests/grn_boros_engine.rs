//! Shared gameplay routes used by the GRN Boros cards.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const P: Player = Player::P0;
const ANGEL: Card = Card(5569);
const FOOD: Card = Card(5246);
const SPIRIT: Card = Card(5326);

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
    assert!(game.legal_actions().iter().any(|action| matches!(
        action,
        Action::AnnounceLibraryTop { object, .. } if object.card == top_spell
    )));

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
    game.move_zone(returning, Zone::Exile);
    game.move_zone(returning, Zone::Battlefield);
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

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
        assert!(angel.keywords.has(Keywords::FLYING | Keywords::VIGILANCE));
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

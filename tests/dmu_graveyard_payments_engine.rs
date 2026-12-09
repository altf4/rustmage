//! Intrinsic graveyard-only costs through the normal casting and payment flow.
mod support;

use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use std::num::NonZeroU16;
use support::*;

const ANY: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 0,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};

const EXILE_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[
        StaticAbilityFragment::SelfGraveyardCastWithAdditionalCosts {
            life: 0,
            additional: AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyardCards(4),
                filter: ANY,
            },
        },
    ],
}];
const EXILE_RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: EXILE_GROUPS,
    extras: &CardExtras {
        static_ability_groups: EXILE_GROUPS,
        self_graveyard_alternative_mana: Some(ManaCost {
            colored: [0, 0, 0, 1, 0, 0],
            generic: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const DISCARD_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[
        StaticAbilityFragment::SelfGraveyardCastWithAdditionalCosts {
            life: 0,
            additional: AdditionalCost {
                kind: EffectChoiceKind::DiscardCards(NonZeroU16::new(2).unwrap()),
                filter: ANY,
            },
        },
    ],
}];
const DISCARD_RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: DISCARD_GROUPS,
    extras: &CardExtras {
        static_ability_groups: DISCARD_GROUPS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn choose_cost(game: &mut Game, cost: CastCostClause) {
    let player = game.actor().unwrap();
    let clause = game
        .observe(player)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == cost && !row.paid)
        .unwrap() as u16;
    act(game, Action::ChooseCastCost { clause });
}

#[test]
fn graveyard_only_alternative_requires_four_other_cards_and_exact_mana() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE_RULES)]);
    let player = Player::P0;
    let mut root = scenario(player);
    let source = put(&mut root, player, "Grizzly Bears", Zone::Graveyard);
    let opponent = put(&mut root, Player::P1, "Forest", Zone::Graveyard);
    let mut material = [0; 4];
    for card in &mut material[..3] {
        *card = put(&mut root, player, "Forest", Zone::Graveyard);
    }
    root.state.players[player.index()].mana = [0, 0, 0, 1, 0, 3];
    let route = Action::AnnounceGraveyardAdditionalCosts { card: source };
    reject(&mut root, route.clone());
    material[3] = put(&mut root, player, "Forest", Zone::Graveyard);
    let mut short = root.clone();
    short.state.players[player.index()].mana[5] = 2;
    reject(&mut short, route.clone());

    act(&mut root, route);
    act(&mut root, Action::BeginOrderedCosts);
    choose_cost(&mut root, CastCostClause::Additional);
    for invalid in [source, opponent] {
        let object = root.object_ref(invalid);
        reject(&mut root, Action::ChooseAdditionalCost { object });
    }
    let mut indexed = root.clone();
    for selected in material {
        let object = root.object_ref(selected);
        let action = Action::ChooseAdditionalCost { object };
        let index = root
            .legal_actions()
            .iter()
            .position(|legal| legal == &action)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut root, action);
        assert_eq!(indexed.snapshot(), root.snapshot());
    }
    choose_cost(&mut root, CastCostClause::Mana);
    pay(&mut root);
    settle(&mut root);
    assert_eq!(root.state.players[player.index()].mana, [0; 6]);
    assert_eq!(root.object_view(source).zone, Zone::Battlefield);
    for selected in material {
        assert_eq!(root.object_view(selected).zone, Zone::Exile);
    }
    assert_eq!(root.object_view(opponent).zone, Zone::Graveyard);

    let mut hand = scenario(player);
    let source = put(&mut hand, player, "Grizzly Bears", Zone::Hand);
    hand.state.players[player.index()].mana = [0, 0, 0, 0, 1, 1];
    cast(&mut hand, source, None);
    settle(&mut hand);
    assert_eq!(hand.object_view(source).zone, Zone::Battlefield);
    assert_eq!(hand.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn printed_mana_and_two_discards_are_independently_mandatory() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &DISCARD_RULES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let first = put(&mut game, player, "Forest", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 1];
    let route = Action::AnnounceGraveyardAdditionalCosts { card: source };
    reject(&mut game, route.clone());
    let second = put(&mut game, player, "Mountain", Zone::Hand);
    act(&mut game, route);
    act(&mut game, Action::BeginOrderedCosts);
    choose_cost(&mut game, CastCostClause::Mana);
    pay(&mut game);
    choose_cost(&mut game, CastCostClause::Additional);
    for selected in [first, second] {
        let object = game.object_ref(selected);
        act(&mut game, Action::ChooseAdditionalCost { object });
    }
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

//! Symmetric selective land ability removal over actual and prospective worlds.
use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const SUN_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::LandsLoseNonmanaAbilities],
}];

const SUN: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: SUN_GROUPS,
    extras: &CardExtras {
        static_ability_groups: SUN_GROUPS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn land_nonmana_removal_preserves_mana_and_later_grants_and_rechecks_entry() {
    let definition = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &SUN)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, definition, Zone::Hand);
        let field = put(&mut game, player, "Field of Ruin", Zone::Battlefield);
        let other_field = put(
            &mut game,
            player.other(),
            "Field of Ruin",
            Zone::Battlefield,
        );
        let forest = put(&mut game, player, "Forest", Zone::Battlefield);
        let gate = put(&mut game, player, "Gateway Plaza", Zone::Hand);
        let grant_source = game.object_ref(forest);
        game.grant_keyword_effects(&[field], grant_source, Keywords::HASTE);
        let destroy = Action::AnnounceActivate {
            card: field,
            ability: 1,
            counter_payment: Counters::default(),
        };
        assert!(game.legal_actions().contains(&destroy));
        assert!(game.object_view(field).keywords.contains(Keywords::HASTE));

        cast(&mut game, source, None);
        settle(&mut game);
        reject(&mut game, destroy.clone());
        assert!(!game.object_view(field).keywords.contains(Keywords::HASTE));
        game.grant_keyword_effects(&[field], grant_source, Keywords::FLYING);
        assert!(game.object_view(field).keywords.contains(Keywords::FLYING));

        act(&mut game, Action::PlayLand { card: gate });
        assert_eq!(game.state.pending, Pending::Priority);
        assert!(game.state.stack.is_empty());
        assert!(!game.object_view(gate).tapped);
        assert!(game.object_view(gate).has_subtype("Gate"));
        act(&mut game, Action::TapMana { card: forest });
        let offer = game
            .legal_actions()
            .into_iter()
            .find(|action| matches!(action, Action::ActivateMana { card, .. } if *card == gate))
            .unwrap();
        act(&mut game, offer);
        assert!(game.object_view(gate).tapped);

        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(player.other()));
        reject(
            &mut game,
            Action::AnnounceActivate {
                card: other_field,
                ability: 1,
                counter_payment: Counters::default(),
            },
        );
        let offer = game
            .legal_actions()
            .into_iter()
            .find(|action| {
                matches!(action, Action::TapMana { card } | Action::ActivateMana { card, .. } if *card == other_field)
            })
            .unwrap();
        act(&mut game, offer);
        assert!(game.object_view(other_field).tapped);

        game.move_object(source, Zone::Graveyard);
        game.give_priority();
        assert!(game.legal_actions().contains(&destroy));
        assert!(game.object_view(field).keywords.contains(Keywords::HASTE));
    }
}

#[test]
fn redundant_land_nonmana_removers_share_effective_land_rows_in_the_menu() {
    const WIDTH: usize = 96;
    const PROVIDERS: usize = 24;
    let definition = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &SUN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let lands: Vec<_> = (0..WIDTH)
        .map(|_| put(&mut game, player, "Forest", Zone::Battlefield))
        .collect();
    for _ in 0..WIDTH {
        put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    }
    for _ in 0..PROVIDERS - 1 {
        spawn(&mut game, player, definition, Zone::Battlefield);
    }
    let last = spawn(&mut game, player, definition, Zone::Hand);
    cast(&mut game, last, None);
    settle(&mut game);

    Game::take_land_nonmana_rows();
    let actions = game.legal_actions();
    let work = Game::take_land_nonmana_rows();
    let bound = WIDTH * 12 + PROVIDERS * 4;
    assert!(work > 0 && work < bound, "{work} rows exceeds {bound}");
    let mana: Vec<_> = actions
        .into_iter()
        .filter_map(|action| match action {
            Action::TapMana { card } => Some(card),
            _ => None,
        })
        .collect();
    assert_eq!(mana, lands);
}

#[test]
fn mixed_layer_land_nonmana_removal_stays_bounded_with_kwende() {
    let definition = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &SUN)]);
    let player = Player::P0;
    for (providers, width) in [(12, 48), (4, 48), (12, 96)] {
        let mut game = scenario(player);
        for _ in 1..providers {
            spawn(&mut game, player, definition, Zone::Battlefield);
        }
        let last = spawn(&mut game, player, definition, Zone::Hand);
        cast(&mut game, last, None);
        settle(&mut game);
        let danitha = put(
            &mut game,
            player,
            "Danitha Capashen, Paragon",
            Zone::Battlefield,
        );
        put(
            &mut game,
            player,
            "Kwende, Pride of Femeref",
            Zone::Battlefield,
        );
        let lands: Vec<_> = (0..width)
            .map(|_| put(&mut game, player, "Forest", Zone::Battlefield))
            .collect();

        Game::take_land_nonmana_rows();
        let actions = game.legal_actions();
        let work = Game::take_land_nonmana_rows();
        assert!(game.keywords(danitha).contains(Keywords::DOUBLE_STRIKE));
        let mana: Vec<_> = actions
            .into_iter()
            .filter_map(|action| match action {
                Action::TapMana { card } => Some(card),
                _ => None,
            })
            .collect();
        assert_eq!(mana, lands);

        let bound = 12 * (width + providers);
        assert!(
            (1..bound).contains(&work),
            "{providers} sources and {width} lands visited {work} rows, expected fewer than {bound}"
        );
    }
}

#[test]
fn a_shared_conditional_recipient_still_orders_its_keyword_provider_first() {
    let definition = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &SUN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let kwende = put(
        &mut game,
        player,
        "Kwende, Pride of Femeref",
        Zone::Battlefield,
    );
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    for _ in 0..2 {
        spawn(&mut game, player, definition, Zone::Battlefield);
    }
    assert!(!game.keywords(bear).contains(Keywords::DOUBLE_STRIKE));

    let source = game.object_ref(kwende);
    game.grant_keyword_effects(&[bear], source, Keywords::FIRST_STRIKE);
    assert!(game.keywords(bear).contains(Keywords::DOUBLE_STRIKE));
    assert!(
        game.legal_actions()
            .contains(&Action::TapMana { card: forest })
    );
}

#[test]
fn simultaneous_sun_does_not_remove_the_entering_lands_own_replacement_but_prevents_its_trigger() {
    let definition = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &SUN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let sun = spawn(&mut game, player, definition, Zone::Hand);
    let land = put(&mut game, player, "Gateway Plaza", Zone::Hand);
    let entrants = [sun, land].map(|id| game.entry_move(id, Zone::Battlefield, false));
    game.stage_entries(entrants.into(), None);
    assert!(!game.advance_entries());
    game.prepare_triggers();
    assert!(game.object_view(land).tapped);
    assert!(game.state.stack.is_empty());
}

#[test]
fn land_nonmana_removal_keeps_a_triggered_mana_ability_from_a_land() {
    const TAP_BONUS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledLandTapManaBonus([
            0, 0, 0, 0, 1, 0,
        ])],
    }];
    const MANA_TRIGGER_LAND: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: TAP_BONUS,
        extras: &CardExtras {
            static_ability_groups: TAP_BONUS,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &SUN), (Card::Forest, &MANA_TRIGGER_LAND)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let sun = spawn(&mut game, player, definition, Zone::Hand);
    let forest = spawn(&mut game, player, Card::Forest, Zone::Battlefield);
    cast(&mut game, sun, None);
    settle(&mut game);
    let before = game.state.players[player.index()].mana[4];
    act(&mut game, Action::TapMana { card: forest });
    assert_eq!(game.state.players[player.index()].mana[4], before + 2);
    assert!(game.state.stack.is_empty());
}

#[test]
fn the_active_sun_keeps_printed_land_mana_in_spell_funding() {
    let definition = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &SUN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let sun = spawn(&mut game, player, definition, Zone::Hand);
    let forests = [0, 1].map(|_| put(&mut game, player, "Forest", Zone::Battlefield));
    let gate = put(&mut game, player, "Gateway Plaza", Zone::Hand);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, sun, None);
    settle(&mut game);
    act(&mut game, Action::PlayLand { card: gate });
    game.state.players[player.index()].mana = [0; 6];

    act(&mut game, Action::AnnounceCast { card: spell });
    for card in forests {
        act(&mut game, Action::TapMana { card });
    }
    choose(&mut game, |action| {
        matches!(
            action,
            Action::ActivateMana { card, production, .. } | Action::AnnounceMana { card, production, .. }
                if *card == gate && *production == [0, 1, 0, 0, 0, 0]
        )
    });
    if game
        .state
        .announcing
        .as_ref()
        .is_some_and(|candidate| matches!(candidate.item.kind, StackKind::ActivatedAbility { .. }))
    {
        pay(&mut game);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    assert!(
        game.state.players[player.index()]
            .mana
            .iter()
            .all(|&amount| amount == 0)
    );
}

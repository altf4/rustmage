//! Public as-entry exile, exact incarnation links, and optional free casting.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const LINKED_MANA_VALUE: StatExpr = StatExpr {
    value: StatValue::LinkedExileManaValue,
    multiplier: 1,
    offset: 0,
};

const LORE: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::HASTE,
    extras: &CardExtras {
        entry_link_graveyard_exile: Some(SearchFilter::Kinds(INSTANT_KIND | SORCERY_KIND)),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DynamicStats {
            power: Some(LINKED_MANA_VALUE),
            toughness: Some(LINKED_MANA_VALUE),
        })],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtCombatDamage,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_sacrifice(SacrificeFilter::SOURCE, 1),
            Instruction::CastOneLinkedDuringResolution,
        ],
    }],
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn mandatory_public_entry_exile_links_only_the_live_successful_card() {
    let lore_card = Card::from_name("Air Elemental").unwrap();
    let _fixture = fixture_rules::activate(&[(lore_card, &LORE)]);
    let owner = Player::P0;
    let other = owner.other();
    let mut game = scenario(owner);
    let lore = spawn(&mut game, owner, lore_card, Zone::Hand);
    let instant = put(&mut game, owner, "Thrill of Possibility", Zone::Graveyard);
    let sorcery = put(&mut game, owner, "Divination", Zone::Graveyard);
    let land = put(&mut game, owner, "Island", Zone::Graveyard);
    let foreign = put(&mut game, other, "Divination", Zone::Graveyard);
    cast(&mut game, lore, None);
    passes(&mut game);
    assert_eq!(game.state.pending, Pending::EntryExile { player: owner });
    let chosen = game.object_ref(sorcery);
    let candidates = [game.object_ref(instant), chosen];
    for player in [owner, other] {
        let view = game.observe(player).entry_exile.unwrap();
        assert_eq!(view.maximum, 1);
        assert_eq!(view.candidates, candidates);
        assert!(view.selected.is_empty());
    }
    reject(&mut game, Action::FinishEntryExile);
    for invalid in [land, foreign] {
        let object = game.object_ref(invalid);
        reject(&mut game, Action::ChooseEntryExile { object });
    }

    let entry = Action::ChooseEntryExile { object: chosen };
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|item| item == &entry)
        .unwrap();
    let mut prevented = game.clone();
    with_prevented_zone_move(chosen, || act(&mut prevented, entry.clone()));
    assert_eq!(prevented.object_ref(sorcery), chosen);
    assert_eq!(prevented.object_view(lore).zone, Zone::Graveyard);
    assert_eq!(stats(&prevented, lore), (0, 0));

    let mut indexed = game.clone();
    act(&mut game, entry);
    indexed
        .apply_index(owner, indexed.revision(), index)
        .unwrap();
    assert_eq!(indexed.snapshot(), game.snapshot());
    let source = game.object_ref(lore);
    assert_eq!(game.object_view(sorcery).zone, Zone::Exile);
    assert_eq!(game.object_view(instant).zone, Zone::Graveyard);
    let links = game.observe(other).linked_exile;
    assert_eq!(links.len(), 1);
    assert_eq!(
        (links[0].source, links[0].exiled),
        (source, game.object_ref(sorcery))
    );
    assert_eq!(stats(&game, lore), (3, 3));

    let mut taken = game.clone();
    taken.change_controller(source, other);
    assert_eq!(stats(&taken, lore), (3, 3));

    let mut fresh = game.clone();
    fresh.move_object(lore, Zone::Exile);
    let reentry = fresh.entry_move(lore, Zone::Battlefield, false);
    fresh.stage_entries(vec![reentry], None);
    assert!(fresh.advance_entries());
    let object = fresh.object_ref(instant);
    act(&mut fresh, Action::ChooseEntryExile { object });
    assert_ne!(fresh.object_ref(lore), source);
    assert_eq!(stats(&fresh, lore), (2, 2));
    assert_eq!(fresh.object_view(sorcery).zone, Zone::Exile);

    game.move_object(sorcery, Zone::Graveyard);
    game.move_object(sorcery, Zone::Exile);
    assert_eq!(stats(&game, lore), (0, 0));
    game.restore(&saved).unwrap();
    assert_eq!(game.state.pending, Pending::EntryExile { player: owner });
}

#[test]
fn combat_trigger_pays_exact_sacrifice_and_linked_cast_additional_cost() {
    let lore_card = Card::from_name("Air Elemental").unwrap();
    let _fixture = fixture_rules::activate(&[(lore_card, &LORE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let lore = spawn(&mut game, player, lore_card, Zone::Hand);
    let filler = put(&mut game, player, "Island", Zone::Hand);
    let collateral = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let linked = put(&mut game, player, "Thrill of Possibility", Zone::Graveyard);
    let unlinked = put(&mut game, player, "Divination", Zone::Exile);
    cast(&mut game, lore, None);
    passes(&mut game);
    let object = game.object_ref(linked);
    act(&mut game, Action::ChooseEntryExile { object });
    let source = game.object_ref(lore);
    let exiled = game.object_ref(linked);
    assert_eq!(stats(&game, lore), (2, 2));

    for _ in 0..12 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(&mut game, Action::Pass);
    }
    act(&mut game, Action::Attack { card: lore });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    for _ in 0..12 {
        if game.state.pending == (Pending::EffectChoice { player }) {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.pending, Pending::EffectChoice { player });
    let wrong = game.object_ref(collateral);
    reject(&mut game, Action::Sacrifice { object: wrong });

    let mut declined = game.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    assert_eq!(declined.object_ref(lore), source);
    assert_eq!(declined.object_view(linked).zone, Zone::Exile);
    assert_eq!(declined.state.pending, Pending::Priority);

    let mut wrong_incarnation = game.clone();
    wrong_incarnation.move_object(linked, Zone::Graveyard);
    wrong_incarnation.move_object(linked, Zone::Exile);
    act(&mut wrong_incarnation, Action::Sacrifice { object: source });
    assert_eq!(wrong_incarnation.object_view(lore).zone, Zone::Graveyard);
    assert_eq!(wrong_incarnation.state.pending, Pending::Priority);

    act(&mut game, Action::Sacrifice { object: source });
    assert_eq!(game.object_view(lore).zone, Zone::Graveyard);
    assert_eq!(game.state.pending, Pending::ResolutionCasts { player });
    let unlinked = game.object_ref(unlinked);
    reject(
        &mut game,
        Action::CastExiledDuringResolution {
            object: unlinked,
            face: CastFace::Normal,
        },
    );
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object: exiled,
            face: CastFace::Normal,
        },
    );
    for _ in 0..12 {
        if game.state.announcing.is_none() {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::PayCosts { .. }
                    | Action::BeginOrderedCosts
                    | Action::ChooseAdditionalCost { .. }
                    | Action::ChooseSpellCost { .. }
            )
        });
    }
    if game.state.pending == (Pending::ResolutionCasts { player }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    assert_eq!(game.object_view(filler).zone, Zone::Graveyard);
    let spell = game.state.stack.last().unwrap();
    assert_eq!(spell.source.unwrap().id, linked);
    assert_eq!(spell.cast.unwrap().payment, [0; 6]);
    settle(&mut game);
    assert_eq!(game.object_view(linked).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
}

//! Exact Rivals of Ixalan graveyard and departure exile permissions.
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const OPPONENT_INSTANT_OR_SORCERY: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 4 | 8,
    relation: 1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

const BORROW: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(OPPONENT_INSTANT_OR_SORCERY)),
        program: &[
            Instruction::ExileTargetsRemember,
            Instruction::GrantRememberedExileAnyTypeCastThenExile,
        ],
    }],
    ..CardRules::EMPTY
};

const OPPONENT_CREATURE: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1,
    relation: 1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

const DEATH_EXILE: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(OPPONENT_CREATURE))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: 1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::DepartureOwner,
                amount: AmountValue::DeathEventPower,
            },
            Instruction::GrantExiledResultAnyTypeCastWhileExiled,
        ],
    }],
    ..CardRules::EMPTY
};

fn choose_card(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn paid_borrowed_exile_preserves_opponent_card_and_cast_route_after_restore() {
    let carrier = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(carrier, &BORROW)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let borrower = spawn(&mut game, player, carrier, Zone::Hand);
    let opposing = put(&mut game, player.other(), "Divination", Zone::Graveyard);
    let own = put(&mut game, player, "Divination", Zone::Graveyard);
    let creature = put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);

    cast(&mut game, borrower, None);
    pass_pair(&mut game);
    reject(&mut game, choose_card(own));
    reject(&mut game, choose_card(creature));
    act(&mut game, choose_card(opposing));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let mut moved = game.clone();
    moved.move_object(opposing, Zone::Exile);
    settle(&mut moved);
    assert!(moved.observe(player).paid_exile_allowances.is_empty());

    settle(&mut game);
    let offers = game.observe(player).paid_exile_allowances;
    let [offer] = offers.as_slice() else {
        panic!("expected the single exact borrowed spell, got {offers:?}");
    };
    let exact = game.object_ref(opposing);
    assert_eq!(offer.objects, [exact]);
    assert!(offer.spend_any_mana);
    assert!(offer.cast_then_exile);
    let action = Action::AnnounceExileAllowance {
        object: exact,
        allowance: offer.id,
        face: CastFace::Normal,
        flash_surcharge: false,
    };

    game.state.players[player.index()].mana = [0, 0, 0, 3, 0, 0];
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, action.clone());
    pay(&mut game);
    pay(&mut indexed);
    assert_eq!(game.snapshot(), indexed.snapshot());
    let receipt = game.state.stack.last().unwrap().cast.unwrap();
    assert!(receipt.spend_any_mana);
    assert!(receipt.exile_on_graveyard);
    assert_eq!(receipt.payment, [0, 0, 0, 3, 0, 0]);

    settle(&mut game);
    assert_eq!(game.object_view(opposing).zone, Zone::Exile);
    assert_ne!(game.object_ref(opposing), exact);
    assert!(!game.legal_actions().contains(&action));

    indexed.restore(&checkpoint).unwrap();
    indexed.state.players[player.index()].mana = [0, 0, 0, 0, 3, 0];
    act(&mut indexed, action);
    pay(&mut indexed);
    act(&mut indexed, Action::Pass);
    let counter = put(&mut indexed, player.other(), "Cancel", Zone::Hand);
    act(&mut indexed, Action::AnnounceCast { card: counter });
    choose(&mut indexed, |choice| {
        matches!(
            choice,
            Action::ChooseTarget {
                target: Target::Spell(card)
            } if *card == opposing
        )
    });
    pay(&mut indexed);
    settle(&mut indexed);
    assert_eq!(indexed.object_view(opposing).zone, Zone::Exile);
    assert_eq!(indexed.object_view(own).zone, Zone::Graveyard);
}

#[test]
fn attached_death_exiles_signed_lki_power_from_owner_after_simultaneous_departure() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &DEATH_EXILE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let body = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.change_controller(game.object_ref(body), player.other());
    let chest = spawn(&mut game, player, aura, Zone::Hand);
    let land = put(&mut game, player, "Forest", Zone::Library);
    let draw = put(&mut game, player, "Divination", Zone::Library);
    let direct = put(&mut game, player, "Shock", Zone::Library);
    let foreign_top = put(&mut game, player.other(), "Shock", Zone::Library);

    cast(&mut game, chest, Some(Target::Card(body)));
    settle(&mut game);
    assert_eq!(
        game.object_view(chest).attached_to,
        Some(game.object_ref(body))
    );
    let destruction = put(&mut game, player, "Planar Cleansing", Zone::Hand);
    cast(&mut game, destruction, None);
    settle(&mut game);

    for id in [body, chest] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(game.object_view(foreign_top).zone, Zone::Library);
    for id in [land, draw, direct] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    let observation = game.observe(player);
    assert!(observation.exile_permissions.iter().any(|row| {
        row.object == game.object_ref(draw)
            && row.player == player
            && row.expiry == ExilePlayExpiry::WhileExiled
            && row.cast_only
            && row.spend_any_mana
    }));
    assert!(
        !game
            .legal_actions()
            .contains(&Action::PlayLand { card: land })
    );

    game.state.players[player.index()].mana = [0, 0, 0, 3, 0, 0];
    act(&mut game, Action::AnnounceExile { card: draw });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(draw).zone, Zone::Graveyard);
    assert_eq!(game.object_view(direct).zone, Zone::Exile);
}

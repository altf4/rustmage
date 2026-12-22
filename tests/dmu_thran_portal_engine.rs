//! Additional life costs from the actual mana ability source.

use crate::support::*;
use rustmage::Card;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const RED: Mana = [0, 0, 0, 1, 0, 0];
const WHITE: Mana = [1, 0, 0, 0, 0, 0];
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];
const CHOSEN_TYPE: StaticAbilityGroup = StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Type,
    fragments: &[StaticAbilityFragment::ChosenBasicLandTypeInAddition],
};
const PAY_LIFE: StaticAbilityGroup = StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::SourceManaActivationAdditionalLife(1)],
};
const PORTAL: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessAtMostTwo,
    static_groups: &[CHOSEN_TYPE, PAY_LIFE],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::BasicLandType),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const TWO_LIFE: CardRules = CardRules {
    static_groups: &[
        CHOSEN_TYPE,
        PAY_LIFE,
        StaticAbilityGroup {
            line: 3,
            ..PAY_LIFE
        },
    ],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            life: 1,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed(WHITE))],
    }],
    ..PORTAL
};
const LAND_GRANT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::LandMana {
            recipients: LandManaRecipients::YouControl,
            production: ManaProduction::Fixed(RED),
        }],
    }],
    ..CardRules::EMPTY
};

fn play_portal(game: &mut Game, player: Player, template: Card) -> CardId {
    let source = spawn(game, player, template, Zone::Hand);
    act(game, Action::PlayLand { card: source });
    act(
        game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::BasicLandType(BasicLandType::Forest),
        },
    );
    source
}

#[test]
fn chosen_intrinsic_ability_requires_life_even_with_an_empty_mana_pool() {
    let template = Card::from_name("Multiversal Passage").unwrap();
    let _rules = fixture_rules::activate(&[(template, &PORTAL)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        for _ in 0..2 {
            put(&mut game, player, "Mountain", Zone::Battlefield);
        }
        put(&mut game, player.other(), "Forest", Zone::Battlefield);
        let portal = play_portal(&mut game, player, template);
        assert!(!game.object_view(portal).tapped);
        assert!(game.has_subtype(portal, "Forest"));
        game.state.players[player.index()].mana = [0; 6];
        reject(&mut game, Action::TapMana { card: portal });
        choose(&mut game, |action| {
            matches!(action, Action::AnnounceMana {card, production, ..}
                if *card == portal && *production == GREEN)
        });
        pay(&mut game);
        assert_eq!(game.state.players[player.index()].life, 19);
        assert_eq!(game.state.players[player.index()].mana, GREEN);
        assert!(game.object_view(portal).tapped);

        game.state.land_played = false;
        let fourth_land = play_portal(&mut game, player, template);
        assert!(game.object_view(fourth_land).tapped);
    }
}

#[test]
fn printed_and_externally_granted_mana_pay_every_live_life_increase() {
    let template = Card::from_name("Multiversal Passage").unwrap();
    let donor = Card::from_name("Wrenn and Realmbreaker").unwrap();
    let _rules = fixture_rules::activate(&[(template, &TWO_LIFE), (donor, &LAND_GRANT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let portal = play_portal(&mut game, player, template);
    let grantor = spawn(&mut game, player, donor, Zone::Battlefield);
    game.add_counter(grantor, CounterKind::Loyalty, 4);
    let plain_land = put(&mut game, player, "Forest", Zone::Battlefield);
    game.state.players[player.index()].mana = [0; 6];
    game.state.players[player.index()].life = 2;
    reject(
        &mut game,
        Action::ActivateMana {
            card: portal,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: WHITE,
        },
    );

    game.state.players[player.index()].life = 20;
    let mut printed = game.clone();
    act(
        &mut printed,
        Action::ActivateMana {
            card: portal,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: WHITE,
        },
    );
    assert_eq!(printed.state.players[player.index()].life, 17);
    assert_eq!(printed.state.players[player.index()].mana, WHITE);

    let grantor = game.object_ref(grantor);
    reject(
        &mut game,
        Action::TapGrantedMana {
            card: portal,
            grantor,
            production: RED,
        },
    );
    act(
        &mut game,
        Action::AnnounceGrantedMana {
            card: portal,
            grantor,
            production: RED,
        },
    );
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].life, 18);
    act(
        &mut game,
        Action::TapGrantedMana {
            card: plain_land,
            grantor,
            production: RED,
        },
    );
    assert_eq!(game.state.players[player.index()].life, 18);
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 2, 0, 0]);
}

#[test]
fn projected_mana_uses_share_life_and_a_retained_activation_replays_its_cost() {
    let template = Card::from_name("Multiversal Passage").unwrap();
    let _rules = fixture_rules::activate(&[(template, &PORTAL)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = play_portal(&mut game, player, template);
    game.state.land_played = false;
    let second = play_portal(&mut game, player, template);
    let spell = put(&mut game, player, "Elvish Archdruid", Zone::Hand);
    game.state.players[player.index()].mana = COLORLESS;
    game.state.players[player.index()].life = 1;
    reject(&mut game, Action::AnnounceCast { card: spell });

    game.state.players[player.index()].life = 3;
    // Capture the two real mana payments through the foreign-choice rollback path.
    game.state.cast_rollback = Some(Box::new(cast_rollback::CastRollback::new(
        game.state.clone(),
        player,
        spell,
    )));
    act(&mut game, Action::AnnounceCast { card: spell });
    let mut assisted = game.clone();
    let attempt = assisted.attempt_view(player).unwrap().attempt_id;
    let rev = assisted.revision();
    let before = assisted.snapshot();
    let denied = assisted
        .auto_pay_mana(player, rev, attempt, &Default::default())
        .unwrap();
    assert!(denied.actions.is_empty());
    assert_eq!(assisted.snapshot(), before);
    let paid = assisted
        .auto_pay_mana(
            player,
            rev,
            attempt,
            &rustmage::AutoTapOptions {
                allow_life_payment: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(paid.status, rustmage::AutoTapStatus::Completed);
    assert_eq!(assisted.state.players[player.index()].life, 1);
    assert!(assisted.object_view(first).tapped && assisted.object_view(second).tapped);
    for source in [first, second] {
        choose(&mut game, |action| {
            matches!(action, Action::ActivateMana { card, production, .. }
                if *card == source && *production == GREEN)
        });
    }
    assert_eq!(game.state.players[player.index()].life, 1);
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 0, 2, 1]);
    game.finish_cast_rollback(false);
    let saved = game.snapshot();
    let mut restored = game.clone();
    let keep = Action::ChooseManaRollback { keep: true };
    for expected_life in [2, 1] {
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &keep)
            .unwrap();
        restored
            .apply_index(player, game.revision(), index)
            .unwrap();
        act(&mut game, keep.clone());
        assert_eq!(restored.snapshot(), game.snapshot());
        assert_eq!(game.state.players[player.index()].life, expected_life);
    }
    assert_eq!(game.state.players[player.index()].life, 1);
    assert!(game.object_view(first).tapped);
    assert!(game.object_view(second).tapped);
    assert_eq!(game.object_view(spell).zone, Zone::Hand);

    restored.restore(&saved).unwrap();
    for _ in 0..2 {
        act(&mut restored, Action::ChooseManaRollback { keep: false });
    }
    assert_eq!(restored.state.players[player.index()].life, 3);
    assert_eq!(restored.state.players[player.index()].mana, COLORLESS);
    assert!(!restored.object_view(first).tapped);
    assert!(!restored.object_view(second).tapped);
}

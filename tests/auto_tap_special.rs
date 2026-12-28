//! Special-payment observations mirror the current menu without new actions.
use crate::support::*;
use rustmage::{Card, ManaPaymentAction, RoomDoor};
use rustmage_core::engine::*;

fn check_choices(game: &Game, expected: ManaPaymentAction) {
    let actor = game.actor().unwrap();
    let view = game.observe(actor);
    let payments = &view.special_mana_payments;
    assert_eq!(game.legal_action_space().special_mana_payments, *payments);
    assert!(!payments.is_empty());
    assert!(payments.iter().all(|choice| choice.action == expected));
    let actions = game.legal_actions();
    let offered: Vec<_> = actions
        .iter()
        .filter(|a| {
            matches!(
                a,
                Action::PayFaceUp { .. }
                    | Action::PayRoomUnlock { .. }
                    | Action::PayPlot { .. }
                    | Action::PayForetell { .. }
                    | Action::PaySuspend { .. }
                    | Action::PayResolutionMana { .. }
                    | Action::PayCompanion { .. }
            )
        })
        .cloned()
        .collect();
    assert_eq!(
        payments
            .iter()
            .copied()
            .map(Action::from)
            .collect::<Vec<_>>(),
        offered
    );
    assert!(game.observe(actor.other()).special_mana_payments.is_empty());

    let action = Action::from(payments[0]);
    let index = actions.iter().position(|a| *a == action).unwrap();
    let mut raw = game.clone();
    let mut indexed = game.clone();
    act(&mut raw, action);
    indexed
        .apply_index(actor, indexed.revision(), index)
        .unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    indexed.restore(&game.snapshot()).unwrap();
    assert_eq!(indexed.observe(actor).special_mana_payments, *payments);
}

#[test]
fn plot_and_foretell_only_expose_current_allocations_to_the_payer() {
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let card = put(&mut game, p, "Slickshot Show-Off", Zone::Hand);
        let mountain = put(&mut game, p, "Mountain", Zone::Battlefield);
        game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
        act(&mut game, Action::AnnouncePlot { card });
        assert!(game.observe(p).special_mana_payments.is_empty());
        act(&mut game, Action::TapMana { card: mountain });
        check_choices(&game, ManaPaymentAction::PayPlot);
        let mut game = scenario(p);
        let card = put(&mut game, p, "Behold the Multiverse", Zone::Hand);
        let object = game.object_ref(card);
        game.state.players[p.index()].mana = [0, 2, 0, 1, 0, 0];
        act(&mut game, Action::AnnounceForetell { object });
        check_choices(&game, ManaPaymentAction::PayForetell);
        assert_eq!(game.observe(p).special_mana_payments.len(), 2);
    }
}

#[test]
fn suspend_payment_is_private_and_funds_the_exact_special_action() {
    use rustmage_core::cards::{
        Effect, ManaCost, SuspendCost,
        authored::{CardExtras, CardRules},
        fixture_rules,
    };
    const PRINTED: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        extras: &CardExtras {
            suspend: Some(SuspendCost {
                time: 2,
                cost: ManaCost {
                    colored: [0, 0, 0, 1, 0, 0],
                    generic: 1,
                },
            }),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &PRINTED)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let card = put(&mut game, p, "Hill Giant", Zone::Hand);
        let object = game.object_ref(card);
        game.state.players[p.index()].mana = [1, 1, 0, 0, 0, 0];
        reject(&mut game, Action::AnnounceSuspend { object });
        let mountain = put(&mut game, p, "Mountain", Zone::Battlefield);
        act(&mut game, Action::AnnounceSuspend { object });
        assert!(game.observe(p).special_mana_payments.is_empty());
        assert!(game.observe(p.other()).plot_payment.is_none());
        reject(
            &mut game,
            Action::PaySuspend {
                payment: [1, 1, 0, 0, 0, 0],
            },
        );
        act(&mut game, Action::TapMana { card: mountain });
        reject(
            &mut game,
            Action::PayPlot {
                payment: [1, 0, 0, 1, 0, 0],
            },
        );
        check_choices(&game, ManaPaymentAction::PaySuspend);
        assert_eq!(game.observe(p).special_mana_payments.len(), 2);
    }
}

#[test]
fn face_up_and_room_unlock_payments_follow_the_selected_object() {
    let p = Player::P0;
    let mut game = scenario(p);
    let card = put(&mut game, p, "Basilica Stalker", Zone::Hand);
    announce_hand_disguise(&mut game, card);
    assert!(game.observe(p).special_mana_payments.is_empty());
    pay(&mut game);
    settle(&mut game);
    choose(&mut game, |a| matches!(a, Action::BeginFaceUp { .. }));
    check_choices(&game, ManaPaymentAction::PayFaceUp);

    let mut game = scenario(p);
    let card = put(&mut game, p, "Unholy Annex // Ritual Chamber", Zone::Hand);
    act(
        &mut game,
        Action::AnnounceRoom {
            card,
            door: RoomDoor::Left,
            flash_surcharge: false,
        },
    );
    pay(&mut game);
    settle(&mut game);
    choose(&mut game, |a| matches!(a, Action::BeginRoomUnlock { .. }));
    check_choices(&game, ManaPaymentAction::PayRoomUnlock);
}

#[test]
fn resolution_payment_excludes_the_decline_action() {
    let p = Player::P1;
    let mut game = scenario(p);
    let sage = put(&mut game, p, "Unassuming Sage", Zone::Hand);
    cast(&mut game, sage, None);
    for _ in 0..4 {
        act(&mut game, Action::Pass);
    }
    assert!(
        game.legal_actions()
            .contains(&Action::DeclineResolutionMana)
    );
    check_choices(&game, ManaPaymentAction::PayResolutionMana);
}

#[test]
fn companion_payment_preserves_the_special_action_menu() {
    let p = Player::P0;
    let mut opening = Game::new_with_companions(
        Config {
            decks: [vec![Card::Forest; 60], vec![Card::Island; 60]],
            starting_player: p,
            seed: 3882,
            deck_rules: DeckRules::Constructed,
        },
        OutsideGameConfig {
            mode: OutsideGameMode::ConstructedSideboard,
            pools: [
                vec![Card::from_name("Keruga, the Macrosage").unwrap()],
                vec![],
            ],
        },
    )
    .unwrap();
    act(&mut opening, Action::ChooseCompanion { index: Some(0) });
    act(&mut opening, Action::ChooseCompanion { index: None });
    let mut game = scenario(p);
    game.state.outside_game = opening.state.outside_game;
    game.state.players[p.index()].mana = [0, 0, 0, 0, 2, 1];
    act(&mut game, Action::BeginCompanion);
    check_choices(&game, ManaPaymentAction::PayCompanion);
}

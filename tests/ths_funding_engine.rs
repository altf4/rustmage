//! Funding checks shared by fresh activation proposals at priority.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::{funding::FundingGoal, *},
};

const P: Player = Player::P0;
const DRAW: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};

fn draw_goal(game: &Game, card: CardId) -> FundingGoal {
    FundingGoal {
        actor: P,
        required: [0, 0, 0, 1, 0, 0],
        generic: 0,
        reserve: None,
        source: Some((
            game.object_ref(card),
            0,
            Counters::default(),
            Card::HillGiant,
            None,
            ActivationCostRoute::Printed,
        )),
    }
}

fn empty_pool_army(count: usize) -> (Game, Vec<CardId>) {
    let mut game = scenario(P);
    game.state.players[P.index()].mana = [0; 6];
    let army = (0..count)
        .map(|_| put(&mut game, P, "Hill Giant", Zone::Battlefield))
        .collect();
    (game, army)
}

fn check_unfunded(game: &Game, army: &[CardId]) {
    Game::limit_next_legality_check(80 * game.state.objects.len());
    let unfunded = game.check_work(|| {
        ability_evaluation::during_visit(game, || {
            army.iter()
                .all(|&card| !game.can_fund(draw_goal(game, card)))
        })
    });
    assert_eq!(unfunded, Some(true), "{} unfunded activations", army.len());
}

#[test]
fn empty_activation_inventory_is_shared_within_a_priority_visit() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DRAW)]);
    for count in [40, 171] {
        let (game, army) = empty_pool_army(count);
        check_unfunded(&game, &army);
    }
}

#[test]
fn hidden_cards_cannot_change_priority_funding_work_or_visible_choices() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DRAW)]);
    let (base, army) = empty_pool_army(171);
    for (owner, zone) in [
        (P.other(), Zone::Hand),
        (P.other(), Zone::Library),
        (P, Zone::Library),
        (P, Zone::Hand),
    ] {
        let games = ["Bear Cub", "Chromatic Orrery"].map(|name| {
            let mut game = base.clone();
            put(&mut game, owner, name, zone);
            check_unfunded(&game, &army);
            (name, game)
        });
        let [bear, orrery] = games.map(|(name, game)| {
            Game::limit_next_legality_check(80 * game.state.objects.len());
            let menu = game.legal_action_space();
            assert!(!menu.manual_actions, "{owner:?} {zone:?} {name}");
            (game, menu.choices)
        });
        assert_eq!(bear.1, orrery.1);
        if owner != P || zone == Zone::Library {
            assert_eq!(
                serde_json::to_value(bear.0.observe(P)).unwrap(),
                serde_json::to_value(orrery.0.observe(P)).unwrap(),
                "{owner:?} {zone:?}",
            );
        }
    }
}

#[test]
fn empty_pool_does_not_rule_out_a_free_printed_alternative() {
    const FLEXIBLE: CardRules = CardRules {
        activated: &[ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[ManaCost::ZERO],
                ..ActivationCost::mana_and_tap(ManaCost::with_symbols(0, &[ChoiceColor::Red]))
            },
            &[Instruction::draw(1)],
        )],
        ..DRAW
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &FLEXIBLE)]);
    let (mut game, army) = empty_pool_army(1);
    let card = army[0];
    let action = Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    assert!(game.legal_actions().contains(&action));
    act(&mut game, action);
    let choices = game.legal_actions();
    assert!(!choices.contains(&Action::ChooseActivationCost { cost: 0 }));
    let free = Action::ChooseActivationCost { cost: 1 };
    assert!(choices.contains(&free));
    act(&mut game, free);
    pay(&mut game);
    assert!(game.object_view(card).tapped);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn empty_pool_still_uses_intrinsic_granted_and_contributed_mana() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DRAW)]);
    let mut game = scenario(P);
    game.state.players[P.index()].mana = [0; 6];
    let source = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let activate = |card| Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    assert!(!game.legal_actions().contains(&activate(source)));
    let mut land = game.clone();
    put(&mut land, P, "Mountain", Zone::Battlefield);
    assert!(land.legal_actions().contains(&activate(source)));
    let mut granted = game.clone();
    put(
        &mut granted,
        P,
        "Tazri, Stalwart Survivor",
        Zone::Battlefield,
    );
    // The activating permanent's tap is reserved. A second red creature
    // can use Tazri's restricted mana ability to fund this activation.
    assert!(!granted.legal_actions().contains(&activate(source)));
    put(&mut granted, P, "Hill Giant", Zone::Battlefield);
    assert!(granted.legal_actions().contains(&activate(source)));

    let epic = put(&mut game, P, "Heirloom Epic", Zone::Battlefield);
    for _ in 0..3 {
        put(&mut game, P, "Bear Cub", Zone::Battlefield);
    }
    let menu = game.legal_actions();
    assert!(!menu.contains(&activate(source)));
    assert!(menu.contains(&activate(epic)));
}

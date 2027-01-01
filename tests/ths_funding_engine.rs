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

#[test]
fn empty_activation_inventory_is_shared_within_a_priority_visit() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DRAW)]);
    for count in [40, 171] {
        let mut game = scenario(P);
        game.state.players[P.index()].mana = [0; 6];
        let army: Vec<_> = (0..count)
            .map(|_| put(&mut game, P, "Hill Giant", Zone::Battlefield))
            .collect();
        Game::limit_next_legality_check(80 * game.state.objects.len());
        let unfunded = game.check_work(|| {
            ability_evaluation::during_visit(&game, || {
                army.iter()
                    .all(|&card| !game.can_fund(draw_goal(&game, card)))
            })
        });
        assert_eq!(unfunded, Some(true), "{count} unfunded activations");
    }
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

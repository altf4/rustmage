//! Repeated resolution payments with two private cards or one permanent.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[path = "ogw_support/punishment.rs"]
mod costs;
use costs::TWICE;

const DISCARD: Action = Action::ChooseResolutionCost { index: 0 };
const PAY: Action = Action::PayResolutionMana { payment: [0; 6] };
const SACRIFICE: Action = Action::ChooseResolutionCost { index: 1 };

fn begin(game: &mut Game, p: Player) {
    let spell = spawn(game, p, Card::Divination, Zone::Hand);
    cast(game, spell, Some(Target::Player(p.other())));
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.actor(), Some(p.other()));
}

#[test]
fn resolution_sacrifice_routes_share_prohibition_checks_across_candidates() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &TWICE)]);
    let p = Player::P0;
    for width in [40, 171] {
        let mut game = scenario(p);
        let creatures = (0..width)
            .map(|_| put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield))
            .collect::<Vec<_>>();
        begin(&mut game, p);
        for selected in [false, true] {
            if selected {
                act(&mut game, SACRIFICE);
            }
            Game::take_sacrifice_prohibition_provider_rows();
            let menu = game.legal_actions();
            let rows = Game::take_sacrifice_prohibition_provider_rows();
            assert!(
                rows <= 4 * game.state.objects.len(),
                "{rows} prohibition rows for {width} creatures, selected={selected}"
            );
            assert_eq!(menu.contains(&SACRIFICE), !selected);
            if selected {
                let offered = menu
                    .iter()
                    .filter_map(|a| match a {
                        Action::ChooseAdditionalCost { object } => Some(object.card),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                assert_eq!(offered, creatures);
            }
        }
    }
}

fn object(game: &Game, id: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: game.object_ref(id),
    }
}

#[test]
fn a_pair_stays_private_until_commit_and_the_second_payment_is_recomputed() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &TWICE)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut game = scenario(p);
        let [first, second, last] =
            ["Shock", "Island", "Opt"].map(|card| put(&mut game, q, card, Zone::Hand));
        let other = put(&mut game, p, "Island", Zone::Hand);
        let victim = put(&mut game, q, "Grizzly Bears", Zone::Battlefield);
        put(&mut game, q, "Forest", Zone::Battlefield);
        begin(&mut game, p);
        let select = [first, second, last, other, victim].map(|id| object(&game, id));
        assert!(
            !game
                .legal_actions()
                .iter()
                .any(|a| matches!(a, Action::TapMana { .. }))
        );
        act(&mut game, DISCARD);
        for i in [3, 4] {
            reject(&mut game, select[i].clone());
        }
        act(&mut game, select[0].clone());
        assert_eq!(
            game.observe(q).resolution_payment.unwrap().selected_objects,
            [game.object_ref(first)]
        );
        assert!(
            game.observe(p)
                .resolution_payment
                .unwrap()
                .selected_objects
                .is_empty()
        );
        assert_eq!(game.object_view(first).zone, Zone::Hand);
        reject(&mut game, PAY);
        reject(&mut game, select[0].clone());
        let mut change = game.clone();
        act(&mut change, SACRIFICE);
        assert!(
            change
                .observe(q)
                .resolution_payment
                .unwrap()
                .selected_objects
                .is_empty()
        );
        act(&mut change, select[4].clone());
        act(&mut change, PAY);
        reject(&mut change, SACRIFICE);
        act(&mut change, Action::DeclineResolutionMana);
        assert_eq!(change.object_view(victim).zone, Zone::Graveyard);
        assert_eq!(change.object_view(first).zone, Zone::Hand);
        assert_eq!(change.state.players[q.index()].life, 15);

        act(&mut game, select[1].clone());
        reject(&mut game, select[2].clone());
        act(&mut game, PAY);
        assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        assert_eq!(game.object_view(second).zone, Zone::Graveyard);
        assert_eq!(game.object_view(last).zone, Zone::Hand);
        reject(&mut game, DISCARD);
        reject(&mut game, Action::Pass);
        let saved = game.snapshot();
        act(&mut game, Action::DeclineResolutionMana);
        assert_eq!(game.state.players[q.index()].life, 15);
        assert!(game.on_battlefield(victim));
        game.restore(&saved).unwrap();
        act(&mut game, SACRIFICE);
        reject(&mut game, select[2].clone());
        act(&mut game, select[4].clone());
        act(&mut game, PAY);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
        assert_eq!(game.state.players[q.index()].life, 20);
        assert!(game.state.resolving.is_none());
    }
}

#[test]
fn both_permanent_types_are_allowed_including_a_creature_land_and_replaced_sacrifices() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &TWICE)]);
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let creature = put(&mut game, q, "Grizzly Bears", Zone::Battlefield);
    game.set_copy_recipe(
        game.object_ref(creature),
        CopyRecipe::new(Card::GrizzlyBears).with_exceptions(CopyExceptions {
            add_card_types: LAND_KIND,
            ..CopyExceptions::NONE
        }),
    );
    assert_eq!(
        game.current_kinds(creature) & (CREATURE_KIND | LAND_KIND),
        CREATURE_KIND | LAND_KIND
    );
    let walker = put(&mut game, q, "Narset, Parter of Veils", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 5);
    let artifact = put(&mut game, q, "Manalith", Zone::Battlefield);
    let ours = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, p, "Leyline of the Void", Zone::Battlefield);
    begin(&mut game, p);
    for id in [creature, walker] {
        act(&mut game, SACRIFICE);
        for other in [artifact, ours] {
            let invalid = object(&game, other);
            reject(&mut game, invalid);
        }
        let choose = object(&game, id);
        act(&mut game, choose);
        act(&mut game, PAY);
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(game.state.players[q.index()].life, 20);
}

#[test]
fn impossible_routes_never_avoid_the_loss_and_life_is_not_a_cost() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &TWICE)]);
    let p = Player::P0;
    let q = p.other();
    for protected in [false, true] {
        let mut game = scenario(p);
        let card = put(&mut game, q, "Shock", Zone::Hand);
        if protected {
            let walker = put(
                &mut game,
                q,
                "Tamiyo, Collector of Tales",
                Zone::Battlefield,
            );
            game.add_counter(walker, CounterKind::Loyalty, 5);
            put(&mut game, q, "Island", Zone::Hand);
            put(&mut game, q, "Grizzly Bears", Zone::Battlefield);
        }
        game.state.players[q.index()].life = 4;
        begin(&mut game, p);
        for _ in 0..2 {
            assert!(game.outcome().is_none());
            reject(&mut game, DISCARD);
            reject(&mut game, SACRIFICE);
            reject(&mut game, PAY);
            act(&mut game, Action::DeclineResolutionMana);
        }
        assert_eq!(game.object_view(card).zone, Zone::Hand);
        assert_eq!(game.state.players[q.index()].life, -6);
        assert!(game.outcome().is_some());
    }
}

#[test]
fn discard_replacements_can_fund_the_second_choice_before_madness_is_stacked() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &TWICE)]);
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let temper = put(&mut game, q, "Fiery Temper", Zone::Hand);
    let liege = put(&mut game, q, "Wilt-Leaf Liege", Zone::Hand);
    begin(&mut game, p);
    reject(&mut game, SACRIFICE);
    act(&mut game, DISCARD);
    for id in [temper, liege] {
        let choose = object(&game, id);
        act(&mut game, choose);
    }
    act(&mut game, PAY);
    assert_eq!(game.object_view(temper).zone, Zone::Exile);
    assert_eq!(game.object_view(liege).zone, Zone::Battlefield);
    assert!(game.state.stack.is_empty());
    reject(&mut game, DISCARD);
    act(&mut game, SACRIFICE);
    let choose = object(&game, liege);
    act(&mut game, choose);
    act(&mut game, PAY);
    assert_eq!(game.object_view(liege).zone, Zone::Graveyard);
    assert_eq!(game.state.players[q.index()].life, 20);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].source.unwrap().id, temper);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::FinishResolutionCasts);
    assert_eq!(game.object_view(temper).zone, Zone::Graveyard);
}

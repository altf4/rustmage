//! Ordered activation payments that expose the top card before a private discard.
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const REMOVAL: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            life: 1,
            sacrifice: true,
            additional: Some(AdditionalCost::mill_and_discard(1)),
            ..ActivationCost::mana(ManaCost::BLACK)
        },
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn activation_requires_a_card_to_mill_before_targets_or_payment() {
    let source = Card::from_name("Omen of the Sea").unwrap();
    let _rules = fixture_rules::activate(&[(source, &REMOVAL)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let enchantment = spawn(&mut game, p, source, Zone::Battlefield);
    let action = activate(enchantment);
    let hand = put(&mut game, p, "Island", Zone::Hand);
    reject(&mut game, action.clone());
    put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    assert!(game.legal_actions().contains(&action));

    let mut empty = game.clone();
    empty.move_object(hand, Zone::Graveyard);
    reject(&mut empty, action.clone());
    let mut unpaid = game.clone();
    unpaid.state.players[p.index()].mana = [0; 6];
    reject(&mut unpaid, action.clone());
    let mut no_life = game.clone();
    no_life.state.players[p.index()].life = 0;
    reject(&mut no_life, action.clone());
    for prohibition in ["Karn's Sylex", "Yasharn, Implacable Earth"] {
        let mut prohibited = game.clone();
        put(&mut prohibited, p.other(), prohibition, Zone::Battlefield);
        reject(&mut prohibited, action.clone());
    }

    while let Some(&card) = game.state.players[p.index()].library.last() {
        game.move_object(card, Zone::Exile);
    }
    reject(&mut game, action.clone());
    assert!(!game.legal_actions().contains(&action));
}

fn begin(game: &mut Game, source: CardId, target: CardId) {
    act(game, activate(source));
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    act(game, Action::BeginOrderedCosts);
}

fn select(game: &Game, kind: CastCostClause) -> Action {
    let clause = game
        .observe(game.actor().unwrap())
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == kind && !row.paid)
        .expect("unpaid activation cost") as u16;
    Action::ChooseCastCost { clause }
}

fn pay_step(game: &mut Game, kind: CastCostClause, discard: CardId) {
    let action = select(game, kind);
    act(game, action);
    match kind {
        CastCostClause::Mana => pay(game),
        CastCostClause::Additional => {
            let object = game.object_ref(discard);
            act(game, Action::ChooseAdditionalCost { object });
        }
        _ => (),
    }
}

#[test]
fn targeted_activation_offers_ordered_costs_before_discard() {
    use CastCostClause::*;
    let source = Card::from_name("Omen of the Sea").unwrap();
    let _rules = fixture_rules::activate(&[(source, &REMOVAL)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let enchantment = spawn(&mut game, p, source, Zone::Battlefield);
    let bear = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let discard = put(&mut game, p, "Island", Zone::Hand);
    let kept = put(&mut game, p, "Shock", Zone::Hand);
    let milled = put(&mut game, p, "Hill Giant", Zone::Library);
    begin(&mut game, enchantment, bear);
    assert_eq!(game.observe(p).cast_costs.unwrap().clauses.len(), 5);
    assert!(game.observe(p).objects.iter().all(|o| o.id != milled));
    let before = game.snapshot();
    reject(&mut game, Action::ChooseCastCost { clause: u16::MAX });
    let mill = select(&game, Mill(1));
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == mill)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut game, mill.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert!(game.observe(p).attempt.unwrap().mana_window_closed);
    reject(&mut game, mill);
    reject(&mut game, Action::BeginOrderedCosts);
    let after = game.snapshot();
    let mut order = [Mill(1), Additional, SacrificeSource, Life(1), Mana];
    for _ in 0..order.len() {
        game.restore(&before).unwrap();
        for (i, &kind) in order.iter().enumerate() {
            pay_step(&mut game, kind, discard);
            let paid = &order[..=i];
            if paid == [Mill(1)] {
                assert_eq!(game.snapshot(), after);
            }
            let other = game.observe(p.other());
            assert!(other.objects.iter().all(|o| o.id != kept));
            assert_eq!(
                other.objects.iter().any(|o| o.id == discard),
                paid.contains(&Additional)
            );
            assert_eq!(
                other.objects.iter().any(|o| o.id == milled),
                paid.contains(&Mill(1))
            );
            assert_eq!(
                game.object_view(enchantment).zone == Zone::Graveyard,
                paid.contains(&SacrificeSource)
            );
            assert_eq!(
                game.state.players[p.index()].life,
                20 - i128::from(paid.contains(&Life(1)))
            );
            assert_eq!(
                game.state.players[p.index()].mana[2],
                8 - u32::from(paid.contains(&Mana))
            );
            assert_eq!(game.object_view(bear).zone, Zone::Battlefield);
        }
        assert!(game.state.announcing.is_none());
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.library_card_count(p), 8);
        settle(&mut game);
        assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
        order.rotate_left(1);
    }
}

#[test]
fn mill_payment_replacements_resume_the_same_unpaid_clauses() {
    use CastCostClause::*;
    let source = Card::from_name("Omen of the Sea").unwrap();
    let _rules = fixture_rules::activate(&[(source, &REMOVAL)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let enchantment = spawn(&mut game, p, source, Zone::Battlefield);
    let bear = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let discarded = put(&mut game, p, "Island", Zone::Hand);
    put(&mut game, p.other(), "Rest in Peace", Zone::Battlefield);
    let top = put(&mut game, p, "Progenitus", Zone::Library);
    begin(&mut game, enchantment, bear);
    pay_step(&mut game, Life(1), discarded);
    pay_step(&mut game, Mill(1), discarded);
    let choice = game.observe(p).zone_replacement_choice.unwrap();
    assert_eq!(choice.from, Zone::Library);
    assert_eq!(choice.card, None);
    assert!(game.observe(p.other()).zone_replacement_choice.is_none());
    reject(
        &mut game,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::Prevent,
        },
    );
    let checkpoint = game.snapshot();
    for (effect, zone) in [
        (ZoneReplacementKind::Exile, Zone::Exile),
        (ZoneReplacementKind::RevealShuffle, Zone::Library),
    ] {
        game.restore(&checkpoint).unwrap();
        act(&mut game, Action::ChooseZoneReplacement { effect });
        assert_eq!(game.object_view(top).zone, zone);
        for kind in [SacrificeSource, Mana, Additional] {
            pay_step(&mut game, kind, discarded);
        }
        assert_eq!(game.state.players[p.index()].life, 19);
        assert_eq!(game.object_view(enchantment).zone, Zone::Exile);
        assert_eq!(game.object_view(discarded).zone, Zone::Exile);
        settle(&mut game);
        assert_eq!(game.object_view(bear).zone, Zone::Exile);
    }
}

#[test]
fn madness_waits_for_the_complete_activation_even_after_milling() {
    use CastCostClause::*;
    let source = Card::from_name("Omen of the Sea").unwrap();
    let _rules = fixture_rules::activate(&[(source, &REMOVAL)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let enchantment = spawn(&mut game, p, source, Zone::Battlefield);
    let bear = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let discarded = put(&mut game, p, "Fiery Temper", Zone::Hand);
    let top = put(&mut game, p, "Fiery Temper", Zone::Library);
    begin(&mut game, enchantment, bear);
    pay_step(&mut game, Mill(1), discarded);
    assert_eq!(game.object_view(top).zone, Zone::Graveyard);
    let additional = select(&game, Additional);
    act(&mut game, additional);
    let object = game.object_ref(top);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    let object = game.object_ref(discarded);
    act(&mut game, Action::ChooseAdditionalCost { object });
    assert_eq!(game.object_view(discarded).zone, Zone::Exile);
    assert!(game.state.stack.is_empty());
    for kind in [Mana, SacrificeSource, Life(1)] {
        pay_step(&mut game, kind, discarded);
    }
    assert_eq!(game.state.stack.len(), 2);
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().id,
        discarded
    );
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::FinishResolutionCasts);
    assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
}

#[test]
fn mill_discard_shares_one_payment_witness_across_hand_and_library() {
    let source = Card::from_name("Omen of the Sea").unwrap();
    let _rules = fixture_rules::activate(&[(source, &REMOVAL)]);
    let p = Player::P0;
    for (width, library) in [(32, 32), (32, 256), (256, 32), (256, 256)] {
        let mut game = scenario(p);
        for _ in game.state.players[p.index()].library.len()..library {
            put(&mut game, p, "Forest", Zone::Library);
        }
        let enchantment = spawn(&mut game, p, source, Zone::Battlefield);
        let bear = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
        let foreign = put(&mut game, p.other(), "Island", Zone::Hand);
        let hand: Vec<_> = (0..width)
            .map(|_| put(&mut game, p, "Island", Zone::Hand))
            .collect();
        game.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
        begin(&mut game, enchantment, bear);
        let additional = select(&game, CastCostClause::Additional);
        act(&mut game, additional);

        let discard = |card| Action::ChooseAdditionalCost {
            object: game.object_ref(card),
        };
        let expected: Vec<_> = hand.iter().copied().map(discard).collect();
        let wrong = discard(foreign);
        let last = expected.last().unwrap().clone();
        let budget = 4_096 + 256 * (width + library);
        let _ = Game::take_choice_checks();
        Game::limit_next_legality_check(budget);
        let menu = game.legal_action_space();
        assert!(!menu.manual_actions, "hand {width}, library {library}");
        assert_eq!(Game::take_choice_checks(), 0, "per-candidate funding");
        assert_eq!(
            menu.choices
                .iter()
                .filter(|a| matches!(a, Action::ChooseAdditionalCost { .. }))
                .cloned()
                .collect::<Vec<_>>(),
            expected
        );

        let index = menu.choices.iter().position(|a| *a == last).unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(p, game.revision(), index).unwrap();
        reject(&mut game, wrong);
        let _ = Game::take_choice_checks();
        Game::limit_next_legality_check(budget);
        act(&mut game, last);
        assert!(Game::take_choice_checks() <= 1);
        assert_eq!(game.snapshot(), indexed.snapshot());
    }
}

#[test]
fn life_replacement_cannot_spend_the_last_card_before_a_required_mill() {
    use CastCostClause::*;
    let source = Card::from_name("Omen of the Sea").unwrap();
    let _rules = fixture_rules::activate(&[(source, &REMOVAL)]);
    let p = Player::P0;
    for cards in [1, 2] {
        let mut game = scenario(p);
        let ashiok = put(
            &mut game,
            p,
            "Ashiok, Wicked Manipulator",
            Zone::Battlefield,
        );
        game.add_counter(ashiok, CounterKind::Loyalty, 5);
        let enchantment = spawn(&mut game, p, source, Zone::Battlefield);
        let bear = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
        let discard = put(&mut game, p, "Island", Zone::Hand);
        while game.state.players[p.index()].library.len() > cards {
            let card = *game.state.players[p.index()].library.last().unwrap();
            game.move_object(card, Zone::Exile);
        }
        let top = *game.state.players[p.index()].library.last().unwrap();
        begin(&mut game, enchantment, bear);
        let life = select(&game, Life(1));
        if cards == 1 {
            assert!(!game.legal_actions().contains(&life));
            reject(&mut game, life);
            pay_step(&mut game, Mill(1), discard);
            pay_step(&mut game, Life(1), discard);
            assert_eq!(game.object_view(top).zone, Zone::Graveyard);
            assert_eq!(game.state.players[p.index()].life, 19);
        } else {
            act(&mut game, life);
            pay_step(&mut game, Mill(1), discard);
            assert_eq!(game.object_view(top).zone, Zone::Exile);
            assert_eq!(game.state.players[p.index()].life, 20);
        }
        for kind in [Additional, SacrificeSource, Mana] {
            pay_step(&mut game, kind, discard);
        }
        assert!(game.state.players[p.index()].library.is_empty());
        assert_eq!(game.state.stack.len(), 1);
    }
}

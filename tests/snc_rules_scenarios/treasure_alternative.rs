//! A separately offered alternative cost accepts only Treasure-produced mana.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const TREASURE: Card = Card::from_catalogue_id(5302);
const RED: Mana = [0, 0, 0, 1, 0, 0];
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const WHITE: Mana = [1, 0, 0, 0, 0, 0];
const ALTERNATIVE: ManaCost = ManaCost {
    colored: [0, 0, 0, 1, 1, 0],
    generic: 0,
};
const CAST_FOR_TREASURE: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfTreasureManaAlternative(
            ALTERNATIVE,
        )],
    }],
    ..CardRules::EMPTY
};

fn alternative(game: &Game, card: CardId) -> Action {
    Action::AnnounceCastWithTreasureAlternative {
        object: game.object_ref(card),
        face: CastFace::Normal,
        cost: ALTERNATIVE,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    }
}

fn treasure_mana(game: &mut Game, treasure: CardId, mana: Mana) {
    choose(game, |action| {
        matches!(action, Action::ActivateMana {
        card, production, ..
    } if *card == treasure && *production == mana)
    });
}

#[test]
fn normal_payment_is_unrestricted_but_the_alternative_spends_only_its_lots() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CAST_FOR_TREASURE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Hill Giant", Zone::Hand);
        let proposed = alternative(&game, spell);
        reject(&mut game, proposed.clone());
        let first = spawn(&mut game, player, TREASURE, Zone::Battlefield);
        reject(&mut game, proposed.clone());
        let mut ordinary = game.clone();
        cast(&mut ordinary, spell, None);
        assert!(
            !ordinary
                .state
                .stack
                .last()
                .unwrap()
                .cast
                .unwrap()
                .treasure_mana_only
        );
        settle(&mut ordinary);
        assert_eq!(ordinary.object_view(first).zone, Zone::Battlefield);

        let second = spawn(&mut game, player, TREASURE, Zone::Battlefield);
        let base = game.state.players[player.index()].mana;
        let checkpoint = game.snapshot();
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|action| *action == proposed)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, proposed);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert!(game.mana_payment_domain().is_none());
        let payment = Action::PayCosts {
            payment: ALTERNATIVE.colored,
        };
        reject(&mut game, payment.clone());
        treasure_mana(&mut game, first, RED);
        assert!(game.mana_payment_domain().is_none());
        reject(&mut game, payment.clone());
        treasure_mana(&mut game, second, GREEN);
        let domain = game.mana_payment_domain().unwrap();
        assert_eq!(domain.available, ALTERNATIVE.colored);
        assert_eq!(domain.required, ALTERNATIVE.colored);
        act(&mut game, payment);
        assert!(!matches!(game.state.pending, Pending::ManaLotSpend { .. }));
        assert_eq!(game.state.players[player.index()].mana, base);
        let cast = game.state.stack.last().unwrap().cast.unwrap();
        assert!(cast.treasure_mana_only && cast.treasure_mana_spent);
        assert_eq!(cast.payment, ALTERNATIVE.colored);
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(indexed.object_view(first).zone, Zone::Battlefield);
        assert_eq!(indexed.object_view(second).zone, Zone::Battlefield);
        assert_eq!(indexed.object_view(spell).zone, Zone::Hand);
    }
}

#[test]
fn the_same_restriction_applies_to_a_tax_on_an_independent_exile_cast() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CAST_FOR_TREASURE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Hill Giant", Zone::Exile);
    game.grant_exile_play_permission(player, game.object_ref(spell), false);
    put(
        &mut game,
        player.other(),
        "Aven Interrupter",
        Zone::Battlefield,
    );
    let proposed = alternative(&game, spell);
    let first = spawn(&mut game, player, TREASURE, Zone::Battlefield);
    let second = spawn(&mut game, player, TREASURE, Zone::Battlefield);
    let third = spawn(&mut game, player, TREASURE, Zone::Battlefield);
    reject(&mut game, proposed.clone());
    let fourth = put(&mut game, player, "Buried Treasure", Zone::Battlefield);
    assert!(game.object_view(fourth).has_subtype("Treasure"));
    assert!(!game.object_view(fourth).is_token());
    let base = game.state.players[player.index()].mana;
    act(&mut game, proposed);
    for (id, mana) in [
        (first, RED),
        (second, GREEN),
        (third, WHITE),
        (fourth, WHITE),
    ] {
        treasure_mana(&mut game, id, mana);
    }
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.required, ALTERNATIVE.colored);
    assert_eq!(domain.generic, 2);
    assert_eq!(domain.available, [2, 0, 0, 1, 1, 0]);
    reject(
        &mut game,
        Action::PayCosts {
            payment: [0, 2, 0, 1, 1, 0],
        },
    );
    act(
        &mut game,
        Action::PayCosts {
            payment: [2, 0, 0, 1, 1, 0],
        },
    );
    assert_eq!(game.state.players[player.index()].mana, base);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
}

#[test]
fn ordinary_mana_can_pay_to_filter_through_a_treasure() {
    // A tap filter in place of the usual sacrifice ability isolates the
    // distinction between mana eligible for a spell and for its activations.
    const FILTER: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                generic: 1,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(TREASURE, &FILTER)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let card = put(&mut g, p, "Security Rhox", Zone::Hand);
        let a = spawn(&mut g, p, TREASURE, Zone::Battlefield);
        let b = spawn(&mut g, p, TREASURE, Zone::Battlefield);
        let cast = alternative(&g, card);
        g.state.players[p.index()].mana = WHITE;
        reject(&mut g, cast.clone());
        g.state.players[p.index()].mana = [2, 0, 0, 0, 0, 0];
        reject(&mut g, cast.clone());
        // Neither white mana can pay the spell. Both can pay for the
        // activated abilities, including when the input is paid separately.
        let first = Action::AnnounceMana {
            card: a,
            ability: 0,
            counter_payment: Counters::default(),
            production: RED,
        };
        let legal = g.legal_actions();
        assert!(
            legal.contains(&first),
            "a separate filter announcement remains legal"
        );
        act(&mut g, first);
        act(&mut g, Action::PayCosts { payment: WHITE });
        act(
            &mut g,
            Action::ActivateMana {
                card: b,
                ability: 0,
                payment: WHITE,
                production: GREEN,
                counter_payment: Counters::default(),
            },
        );
        assert!(g.legal_actions().contains(&cast));
        act(&mut g, cast);
        let goal = g.funding_goal(g.state.announcing.as_ref().unwrap());
        let world = rustmage_core::engine::funding::FundingState::from_game(&g, &goal);
        assert!(world.optimistic(&goal));
        act(
            &mut g,
            Action::PayCosts {
                payment: ALTERNATIVE.colored,
            },
        );
        let receipt = g.state.stack.last().unwrap().cast.unwrap();
        assert!(receipt.treasure_mana_only && receipt.treasure_mana_spent);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        settle(&mut g);
        assert!(g.on_battlefield(card));
    }
}

//! Optional Defiler life costs use normal casting and ordered payment.
mod support;

use rustmage::Card;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use support::*;

const BLUE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OptionalLifeForColoredPermanent(
            ChoiceColor::Blue,
        )],
    }],
    ..CardRules::EMPTY
};

fn pay_ordered(game: &mut Game) {
    for _ in 0..12 {
        let payment = game.legal_actions().into_iter().find(|action| {
            matches!(
                action,
                Action::BeginOrderedCosts | Action::ChooseCastCost { .. } | Action::PayCosts { .. }
            )
        });
        let Some(payment) = payment else {
            assert_eq!(game.state.pending, Pending::Priority);
            return;
        };
        act(game, payment);
    }
    panic!("ordered payment should finish");
}

#[test]
fn each_exact_source_can_offer_a_separate_life_cost_without_generic_spill() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BLUE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
        let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let card = put(&mut game, player, "Picklock Prankster", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card });
        assert_eq!(
            game.observe(player).defiler_offer.unwrap().source.card,
            first
        );
        assert!(game.observe(player.other()).defiler_offer.is_none());

        let mut skip = game.clone();
        act(&mut skip, Action::ChooseDefiler { pay: false });
        reject(&mut skip, Action::ChooseDefiler { pay: false });
        act(&mut skip, Action::ChooseDefiler { pay: true });
        pay_ordered(&mut skip);
        assert_eq!(skip.state.players[player.index()].life, 18);

        let snapshot = game.snapshot();
        let choice = Action::ChooseDefiler { pay: true };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == choice)
            .unwrap();
        let mut raw = game.clone();
        act(&mut raw, choice.clone());
        game.apply_index(player, game.revision(), index).unwrap();
        assert_eq!(game.snapshot(), raw.snapshot());
        assert_eq!(
            raw.observe(player).defiler_offer.unwrap().source.card,
            second
        );

        // There's only one blue symbol, but the second provider still has an
        // independent optional cost. Both payments leave the generic mana.
        act(&mut raw, choice.clone());
        let domain = raw.mana_payment_domain().unwrap();
        assert_eq!(domain.required, [0; 6]);
        assert_eq!(domain.generic, 1);
        pay_ordered(&mut raw);
        assert_eq!(raw.state.players[player.index()].life, 16);
        assert_eq!(
            raw.state.stack.last().unwrap().cast.unwrap().payment,
            [0, 0, 0, 0, 0, 1]
        );

        game.restore(&snapshot).unwrap();
        act(&mut game, choice);
        act(&mut game, Action::ChooseDefiler { pay: false });
        pay_ordered(&mut game);
        assert_eq!(game.state.players[player.index()].life, 18);
    }
}

#[test]
fn defiler_life_is_not_a_phyrexian_symbol_payment() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BLUE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 2];
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let card = put(&mut game, player, "Jace, the Perfected Mind", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card });
    act(&mut game, Action::ChooseSpellCost { cost: 0 });
    act(&mut game, Action::ChooseDefiler { pay: true });
    pay_ordered(&mut game);
    assert_eq!(game.state.players[player.index()].life, 18);
    assert_eq!(
        game.state
            .stack
            .last()
            .unwrap()
            .cast
            .unwrap()
            .phyrexian_life,
        0
    );
    settle(&mut game);
    assert_eq!(game.counter_count(card, CounterKind::Loyalty), 5);
}

#[test]
fn a_free_permanent_still_offers_life_but_off_color_and_nonpermanents_do_not() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BLUE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, player, "Omniscience", Zone::Battlefield);
    let instant = put(&mut game, player, "Opt", Zone::Hand);
    let white = put(&mut game, player, "Savannah Lions", Zone::Hand);
    let blue = put(&mut game, player, "Picklock Prankster", Zone::Hand);
    let free = |card| Action::AnnounceFree {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    let mut instant_branch = game.clone();
    act(&mut instant_branch, free(instant));
    assert!(instant_branch.observe(player).defiler_offer.is_none());
    let mut white_branch = game.clone();
    act(&mut white_branch, free(white));
    assert!(white_branch.observe(player).defiler_offer.is_none());

    game.state.players[player.index()].mana = [0; 6];
    act(&mut game, free(blue));
    assert!(game.observe(player).defiler_offer.is_some());
    let mut unavailable = game.clone();
    unavailable.state.players[player.index()].life = 1;
    reject(&mut unavailable, Action::ChooseDefiler { pay: true });
    act(&mut unavailable, Action::ChooseDefiler { pay: false });

    act(&mut game, Action::ChooseDefiler { pay: true });
    pay_ordered(&mut game);
    assert_eq!(game.state.players[player.index()].life, 18);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().payment,
        [0; 6]
    );
}

#[test]
fn paying_for_the_spell_can_remove_the_defiler_after_the_total_is_locked() {
    const BLUE_WITH_MANA: CardRules = CardRules {
        activated: &[ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 0, 0, 1,
            ]))],
        }],
        ..BLUE
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BLUE_WITH_MANA)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, player, "Picklock Prankster", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseDefiler { pay: true });
    choose(
        &mut game,
        |a| matches!(a, Action::ActivateMana { card, .. } if *card == source),
    );
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    pay_ordered(&mut game);
    assert_eq!(game.state.players[player.index()].life, 18);
    settle(&mut game);
    assert!(game.on_battlefield(spell));
}

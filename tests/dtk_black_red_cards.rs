//! Actual black and red Dragons of Tarkir cards through public actions.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    pay(game);
}

fn pass_until(game: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if done(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
            )
        });
    }
    panic!("timed out advancing turn");
}

fn dash(game: &Game, card: CardId) -> Action {
    Action::AnnounceDash {
        object: game.object_ref(card),
        face: CastFace::Normal,
        origin: PaidCastOrigin::Ordinary,
        flash_surcharge: false,
    }
}

#[test]
fn actual_dash_cards_pay_their_printed_price_and_return_with_owned_haste() {
    for (name, mana, colored, keywords) in [
        (
            "Kolaghan Forerunners",
            3,
            ChoiceColor::Red,
            Keywords::TRAMPLE,
        ),
        ("Kolaghan Skirmisher", 3, ChoiceColor::Black, Keywords::NONE),
        ("Lightning Berserker", 1, ChoiceColor::Red, Keywords::NONE),
        ("Pitiless Horde", 4, ChoiceColor::Black, Keywords::NONE),
        (
            "Reckless Imp",
            2,
            ChoiceColor::Black,
            Keywords::FLYING.union(Keywords::CANT_BLOCK),
        ),
        ("Screamreach Brawler", 2, ChoiceColor::Red, Keywords::NONE),
        ("Sprinting Warbrute", 4, ChoiceColor::Red, Keywords::NONE),
        ("Warbringer", 3, ChoiceColor::Red, Keywords::NONE),
        ("Zurgo Bellstriker", 2, ChoiceColor::Red, Keywords::NONE),
    ] {
        let mut game = scenario(P);
        let card = put(&mut game, P, name, Zone::Hand);
        let mut ordinary = game.clone();
        cast(&mut ordinary, card, None);
        settle(&mut ordinary);
        assert!(!ordinary.keywords(card).contains(Keywords::HASTE), "{name}");
        assert!(ordinary.observe(P).delayed_returns.is_empty(), "{name}");

        let action = dash(&game, card);
        act(&mut game, action);
        pay(&mut game);
        let receipt = game.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(receipt.method, CastMethod::Dash, "{name}");
        assert_eq!(receipt.payment.iter().sum::<u32>(), mana, "{name}");
        assert!(receipt.payment[colored.index()] >= if name == "Pitiless Horde" { 2 } else { 1 });
        settle(&mut game);
        let exact = game.object_ref(card);
        assert!(
            game.keywords(card)
                .contains(Keywords::HASTE.union(keywords)),
            "{name}"
        );
        assert_eq!(game.observe(P).delayed_returns[0].returning.object, exact);

        pass_until(&mut game, |game| game.state.pending == Pending::Attackers);
        act(&mut game, Action::Attack { card });
        act(&mut game, Action::FinishAttackers);
        pass_until(&mut game, |game| {
            game.state
                .stack
                .iter()
                .any(|item| item.kind == StackKind::DelayedReturn)
        });
        assert_eq!(game.state.step, Step::End);
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Hand, "{name}");
    }
}

#[test]
fn dash_companion_abilities_preserve_growth_upkeep_and_must_attack() {
    let mut game = scenario(P);
    let berserker = put(&mut game, P, "Lightning Berserker", Zone::Battlefield);
    put(&mut game, P, "Pitiless Horde", Zone::Battlefield);
    let brute = put(&mut game, P, "Sprinting Warbrute", Zone::Battlefield);
    activate(&mut game, berserker, 0, None);
    settle(&mut game);
    assert_eq!(stats(&game, berserker), (2, 1));

    pass_until(&mut game, |game| game.state.pending == Pending::Attackers);
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: brute });
    act(&mut game, Action::FinishAttackers);
    pass_until(&mut game, |game| {
        game.state.active == P && game.state.step == Step::Upkeep && !game.state.stack.is_empty()
    });
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 18);
    assert_eq!(stats(&game, berserker), (1, 1));
}

#[test]
fn warbringer_reduces_dash_only_and_forerunners_count_friendlies_in_every_zone() {
    let mut game = scenario(P);
    let forerunners = put(&mut game, P, "Kolaghan Forerunners", Zone::Hand);
    let warbringer = put(&mut game, P, "Warbringer", Zone::Battlefield);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&game, forerunners), (2, 3));

    game.state.players[P.index()].mana = [0, 0, 0, 1, 0, 0];
    assert!(
        !game
            .legal_actions()
            .contains(&Action::AnnounceCast { card: forerunners })
    );
    let action = dash(&game, forerunners);
    act(&mut game, action);
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().payment,
        [0, 0, 0, 1, 0, 0]
    );
    settle(&mut game);
    assert_eq!(stats(&game, forerunners), (3, 3));
    game.record_control(game.object_ref(warbringer), Q, None);
    assert_eq!(stats(&game, forerunners), (2, 3));
    game.move_object(ally, Zone::Graveyard);
    assert_eq!(stats(&game, forerunners), (1, 3));
}

fn morph(game: &mut Game, card: CardId) -> ObjectRef {
    act(game, Action::AnnounceMorph { card });
    pay(game);
    settle(game);
    assert_eq!(stats(game, card), (2, 2));
    assert_eq!(game.keywords(card), Keywords::NONE);
    assert_eq!(
        game.observe(Q)
            .face_down_permanents
            .last()
            .unwrap()
            .underlying,
        None
    );
    game.object_ref(card)
}

fn turn_up(game: &mut Game, object: ObjectRef, cost: ManaCost) {
    act(game, Action::BeginMorphFaceUp { object, cost });
    choose(game, |action| matches!(action, Action::PayFaceUp { .. }));
    assert_eq!(game.object_ref(object.card), object);
    assert_eq!(game.counter_count(object.card, CounterKind::PlusOne), 1);
}

#[test]
fn actual_megamorph_cards_turn_up_without_ward_and_get_one_counter() {
    for (name, cost, result, keywords) in [
        ("Ire Shaman", ManaCost::RED, (3, 2), Keywords::MENACE),
        (
            "Kolaghan Stormsinger",
            ManaCost::RED,
            (2, 2),
            Keywords::HASTE,
        ),
        (
            "Marang River Skeleton",
            ManaCost::with_symbols(3, &[ChoiceColor::Black]),
            (2, 2),
            Keywords::NONE,
        ),
        (
            "Marsh Hulk",
            ManaCost::with_symbols(6, &[ChoiceColor::Black]),
            (5, 7),
            Keywords::NONE,
        ),
        (
            "Silumgar Assassin",
            ManaCost::with_symbols(2, &[ChoiceColor::Black]),
            (3, 2),
            Keywords::NO_GREATER_POWER_BLOCKERS,
        ),
        (
            "Stormcrag Elemental",
            ManaCost::with_symbols(4, &[ChoiceColor::Red; 2]),
            (6, 6),
            Keywords::TRAMPLE,
        ),
        (
            "Stormwing Dragon",
            ManaCost::with_symbols(5, &[ChoiceColor::Red; 2]),
            (4, 4),
            Keywords::FLYING.union(Keywords::FIRST_STRIKE),
        ),
    ] {
        let mut game = scenario(P);
        let card = put(&mut game, P, name, Zone::Hand);
        let object = morph(&mut game, card);
        turn_up(&mut game, object, cost);
        assert_eq!(stats(&game, card), result, "{name}");
        assert!(game.keywords(card).contains(keywords), "{name}");
    }
}

#[test]
fn ire_shaman_grants_this_turn_play_for_the_exact_exiled_card() {
    let mut game = scenario(P);
    let shaman = put(&mut game, P, "Ire Shaman", Zone::Hand);
    let top = put(&mut game, P, "Mountain", Zone::Library);
    let object = morph(&mut game, shaman);
    turn_up(&mut game, object, ManaCost::RED);
    settle(&mut game);
    let exiled = game.object_ref(top);
    assert_eq!(game.object_view(top).zone, Zone::Exile);
    let mut expired = game.clone();
    choose(&mut game, |action| {
        matches!(
            action, Action::PlayExileAllowanceLand { object, .. } if *object == exiled
        )
    });
    assert!(game.on_battlefield(top));
    pass_until(&mut expired, |game| {
        game.state.turn > 4 && game.state.step == Step::Main1
    });
    assert!(!expired.legal_actions().iter().any(|action| matches!(
        action, Action::PlayExileAllowanceLand { object, .. } if *object == exiled
    )));
    assert_eq!(expired.object_view(top).zone, Zone::Exile);
}

#[test]
fn turned_up_stormsinger_and_stormwing_affect_the_exact_target_or_cohort() {
    let mut game = scenario(P);
    let singer = put(&mut game, P, "Kolaghan Stormsinger", Zone::Hand);
    let wing = put(&mut game, P, "Stormwing Dragon", Zone::Hand);
    let ally = put(&mut game, P, "Sparktongue Dragon", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Sparktongue Dragon", Zone::Battlefield);
    let object = morph(&mut game, singer);
    turn_up(&mut game, object, ManaCost::RED);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    settle(&mut game);
    assert!(game.keywords(enemy).contains(Keywords::HASTE));
    assert!(!game.keywords(ally).contains(Keywords::HASTE));

    let object = morph(&mut game, wing);
    turn_up(
        &mut game,
        object,
        ManaCost::with_symbols(5, &[ChoiceColor::Red; 2]),
    );
    settle(&mut game);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(wing, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(enemy, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(singer, CounterKind::PlusOne), 1);
}

#[test]
fn skeleton_regenerates_without_changing_incarnation() {
    let mut game = scenario(P);
    let skeleton = put(&mut game, P, "Marang River Skeleton", Zone::Battlefield);
    let doom = put(&mut game, P, "Murder", Zone::Hand);
    let exact = game.object_ref(skeleton);
    activate(&mut game, skeleton, 0, None);
    settle(&mut game);
    cast(&mut game, doom, Some(Target::Card(skeleton)));
    settle(&mut game);
    assert_eq!(game.object_ref(skeleton), exact);
    assert!(game.on_battlefield(skeleton));
    assert!(game.object_view(skeleton).tapped);
}

#[test]
fn assassin_and_zurgo_recompute_their_opposite_power_restrictions() {
    let mut game = scenario(P);
    let assassin = put(&mut game, P, "Silumgar Assassin", Zone::Battlefield);
    let weaker = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let giant = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let zurgo = put(&mut game, Q, "Zurgo Bellstriker", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: assassin });
    act(&mut game, Action::Attack { card: weaker });
    act(&mut game, Action::FinishAttackers);
    resolve_top(&mut game);
    assert_eq!(game.state.pending, Pending::Blockers);

    let block = |blocker, attacker| Action::Block { blocker, attacker };
    reject(&mut game, block(giant, assassin));
    reject(&mut game, block(zurgo, assassin));
    assert!(game.legal_actions().contains(&block(zurgo, weaker)));
    game.add_counter(assassin, CounterKind::PlusOne, 1);
    assert!(game.legal_actions().contains(&block(giant, assassin)));
    game.add_counter(weaker, CounterKind::PlusOne, 1);
    reject(&mut game, block(zurgo, weaker));

    let mut game = scenario(P);
    let assassin = put(&mut game, P, "Silumgar Assassin", Zone::Hand);
    let small = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let large = put(&mut game, Q, "Rumbling Baloth", Zone::Battlefield);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let object = morph(&mut game, assassin);
    turn_up(
        &mut game,
        object,
        ManaCost::with_symbols(2, &[ChoiceColor::Black]),
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(large),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(small).zone, Zone::Graveyard);
}

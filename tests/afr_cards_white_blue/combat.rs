use super::*;
use crate::support::{act, cast, choose, put, reject, scenario, settle};
use rustmage::{Card, CounterKind, Keywords, Step, Zone};

fn second_main(game: &mut Game, p: Player) {
    for _ in 0..48 {
        if game.observe(p).step == Step::Main2 {
            return;
        }
        choose(game, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::FinishBlockers
                    | Action::AssignDamage { .. }
            )
        });
    }
    panic!("combat did not finish");
}

#[test]
fn blocked_creatures_can_return_while_multiple_unblocked_creatures_draw_once_for_grazilaxx() {
    let p = Player::P0;
    let mut game = scenario(p);
    put(
        &mut game,
        p,
        "Grazilaxx, Illithid Scholar",
        Zone::Battlefield,
    );
    let thief = put(&mut game, p, "Guild Thief", Zone::Battlefield);
    let spy = put(&mut game, p, "Soulknife Spy", Zone::Battlefield);
    let paladin = put(&mut game, p, "Steadfast Paladin", Zone::Battlefield);
    let blocker = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    act(&mut game, activate(thief, 0));
    finish_announcement(&mut game);
    settle(&mut game);
    let damage: i128 = [thief, spy, paladin]
        .into_iter()
        .map(|id| visible(&game, p, id).power)
        .sum();
    attack(&mut game, &[thief, spy, paladin]);
    advance_to(&mut game, &Action::FinishBlockers);
    reject(
        &mut game,
        Action::Block {
            blocker,
            attacker: thief,
        },
    );
    let mut blocked = game.clone();
    act(
        &mut blocked,
        Action::Block {
            blocker,
            attacker: spy,
        },
    );
    act(&mut blocked, Action::FinishBlockers);
    let accept = Action::ChooseOptional { accept: true };
    advance_to(&mut blocked, &accept);
    act(&mut blocked, accept);
    second_main(&mut blocked, p);
    assert_eq!(visible(&blocked, p, spy).zone, Zone::Hand);
    assert_eq!(
        blocked.observe(p).players[p.index()].cards_drawn_this_turn,
        1
    );
    act(&mut game, Action::FinishBlockers);
    second_main(&mut game, p);
    let state = game.observe(p);
    assert_eq!(state.players[p.index()].cards_drawn_this_turn, 2);
    assert_eq!(state.players[p.index()].life, 22);
    assert_eq!(state.players[p.other().index()].life, 20 - damage);
    assert_eq!(
        visible(&game, p, thief).counters.get(CounterKind::PlusOne),
        1
    );
}

#[test]
fn the_talisman_must_be_sacrificed_to_copy_the_damage_dealer_after_it_returns_to_hand() {
    let p = Player::P1;
    let mut game = scenario(p);
    let bearer = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let talisman = put(&mut game, p, "Trickster's Talisman", Zone::Battlefield);
    let other = put(&mut game, p, "Trickster's Talisman", Zone::Battlefield);
    let island = put(&mut game, p, "Island", Zone::Battlefield);
    let bounce = put(&mut game, p, "Unsummon", Zone::Hand);
    equip(&mut game, talisman, bearer);
    assert_eq!(visible(&game, p, bearer).power, 3);
    attack(&mut game, &[bearer]);
    advance_to(&mut game, &Action::FinishBlockers);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.observe(p).stack.len(), 1);
    act(&mut game, Action::TapMana { card: island });
    cast(&mut game, bounce, Some(Target::Card(bearer)));
    pass_pair(&mut game);
    let cost = Action::Sacrifice {
        object: visible(&game, p, talisman).reference,
    };
    advance_to(&mut game, &cost);
    let wrong = Action::Sacrifice {
        object: visible(&game, p, other).reference,
    };
    reject(&mut game, wrong);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    settle(&mut declined);
    assert!(
        declined
            .observe(p)
            .objects
            .iter()
            .all(|o| o.zone != Zone::Battlefield || o.card != Card::GrizzlyBears)
    );
    act(&mut game, cost);
    settle(&mut game);
    let view = game.observe(p);
    let copies: Vec<_> = view
        .objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield && o.card == Card::GrizzlyBears)
        .collect();
    assert_eq!(copies.len(), 1);
    assert_ne!(copies[0].id, bearer);
    assert_eq!(
        (copies[0].power, copies[0].toughness, copies[0].controller),
        (2, 2, p)
    );
    assert_eq!(visible(&game, p, bearer).zone, Zone::Hand);
    assert_eq!(visible(&game, p, talisman).zone, Zone::Graveyard);
    assert_eq!(visible(&game, p, other).zone, Zone::Battlefield);
}

#[test]
fn paladin_class_taxes_opposing_spells_and_its_attack_bonus_recounts_the_other_attackers() {
    let p = Player::P0;
    let mut game = scenario(p);
    let class = put(&mut game, p, "Paladin Class", Zone::Hand);
    let paladin = put(&mut game, p, "Steadfast Paladin", Zone::Battlefield);
    let other = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let shock = put(&mut game, p.other(), "Shock", Zone::Hand);
    let response = put(&mut game, p, "Unsummon", Zone::Hand);
    let island = put(&mut game, p, "Island", Zone::Battlefield);
    cast(&mut game, class, None);
    settle(&mut game);
    let mut taxed = game.clone();
    act(&mut taxed, Action::Pass);
    let before = taxed.observe(p.other()).players[p.other().index()]
        .mana
        .iter()
        .sum::<u32>();
    cast(&mut taxed, shock, Some(Target::Player(p)));
    let after = taxed.observe(p.other()).players[p.other().index()]
        .mana
        .iter()
        .sum::<u32>();
    assert_eq!(before - after, 2);
    for slot in 0..=1 {
        act(&mut game, activate(class, slot));
        finish_announcement(&mut game);
        settle(&mut game);
        assert_eq!(visible(&game, p, paladin).power, 3);
    }
    attack(&mut game, &[paladin, other]);
    act(&mut game, target(paladin));
    let mut reduced = game.clone();
    act(&mut reduced, Action::TapMana { card: island });
    cast(&mut reduced, response, Some(Target::Card(other)));
    settle(&mut reduced);
    settle(&mut game);
    let full = visible(&game, p, paladin);
    let alone = visible(&reduced, p, paladin);
    assert_eq!((full.power, alone.power), (4, 3));
    assert!(full.keywords.contains(Keywords::DOUBLE_STRIKE));
    assert!(alone.keywords.contains(Keywords::DOUBLE_STRIKE));
    second_main(&mut game, p);
    assert_eq!(game.observe(p).players[p.index()].life, 28);
}

#[test]
fn the_book_makes_an_angel_from_actual_life_gain_and_exiles_itself_to_enlighten_that_angel() {
    let p = Player::P0;
    for grant in [false, true] {
        let mut game = scenario(p);
        let book = put(&mut game, p, "The Book of Exalted Deeds", Zone::Battlefield);
        let potion = put(&mut game, p, "Potion of Healing", Zone::Battlefield);
        let plains = [0, 1, 2].map(|_| put(&mut game, p, "Plains", Zone::Battlefield));
        if grant {
            act(&mut game, activate(potion, 0));
            finish_announcement(&mut game);
            settle(&mut game);
        }
        next_main(&mut game, p.other());
        let state = game.observe(p);
        let angels: Vec<_> = state
            .objects
            .iter()
            .filter(|o| o.card == Card::from_catalogue_id(5313) && o.zone == Zone::Battlefield)
            .collect();
        assert_eq!(angels.len(), usize::from(grant));
        if !grant {
            continue;
        }
        let angel = angels[0].id;
        assert_eq!((angels[0].power, angels[0].toughness), (3, 3));
        assert!(angels[0].keywords.contains(Keywords::FLYING));
        reject(&mut game, activate(book, 0));
        next_main(&mut game, p);
        for card in plains {
            act(&mut game, Action::TapMana { card });
        }
        act(&mut game, activate(book, 0));
        act(&mut game, target(angel));
        finish_announcement(&mut game);
        assert_eq!(visible(&game, p, book).zone, Zone::Exile);
        settle(&mut game);
        let protected = visible(&game, p, angel);
        assert_eq!(protected.counters.get(CounterKind::Enlightened), 1);
        assert!(
            protected
                .keywords
                .contains(Keywords::CANT_LOSE_GAME_AND_OPPONENTS_CANT_WIN)
        );
    }
}

#[test]
fn attacking_removes_iymriths_ward_and_combat_damage_draws_up_to_three_after_the_first_draw() {
    let p = Player::P0;
    for starting in [0usize, 2, 3] {
        let mut game = scenario(p);
        let dragon = put(&mut game, p, "Iymrith, Desert Doom", Zone::Battlefield);
        for _ in 0..starting {
            put(&mut game, p, "Forest", Zone::Hand);
        }
        let island = put(&mut game, p.other(), "Island", Zone::Battlefield);
        let bounce = put(&mut game, p.other(), "Unsummon", Zone::Hand);
        attack(&mut game, &[dragon]);
        assert!(visible(&game, p, dragon).tapped);
        let mut vulnerable = game.clone();
        if vulnerable.actor() != Some(p.other()) {
            act(&mut vulnerable, Action::Pass);
        }
        act(&mut vulnerable, Action::TapMana { card: island });
        cast(&mut vulnerable, bounce, Some(Target::Card(dragon)));
        assert_eq!(vulnerable.observe(p).stack.len(), 1);
        settle(&mut vulnerable);
        assert_eq!(visible(&vulnerable, p, dragon).zone, Zone::Hand);
        second_main(&mut game, p);
        let observed = game.observe(p);
        assert_eq!(observed.players[p.other().index()].life, 15);
        let final_hand = (starting + 1).max(3);
        assert_eq!(observed.players[p.index()].hand_count, final_hand);
        assert_eq!(
            observed.players[p.index()].cards_drawn_this_turn,
            (final_hand - starting) as u64
        );
    }
}

use super::*;
use crate::support::{act, cast, put, reject, scenario, settle};
use rustmage::{CounterKind, Keywords, Zone};

#[test]
fn the_afr_sleep_reprint_skips_ordinary_untap_and_allows_the_conjurers_effect_untap() {
    let p = Player::P0;
    let mut game = scenario(p);
    let target_creature = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let conjurer = put(&mut game, p.other(), "Clever Conjurer", Zone::Battlefield);
    let aura = put(&mut game, p, "Charmed Sleep", Zone::Hand);
    assert_eq!(
        visible(&game, p, aura).card,
        rustmage::Card::from_catalogue_id(725)
    );
    cast(&mut game, aura, Some(Target::Card(target_creature)));
    settle(&mut game);
    assert!(visible(&game, p, target_creature).tapped);
    next_main(&mut game, p.other());
    assert!(visible(&game, p, target_creature).tapped);
    act(&mut game, activate(conjurer, 0));
    act(&mut game, target(target_creature));
    finish_announcement(&mut game);
    settle(&mut game);
    assert!(!visible(&game, p, target_creature).tapped);
    assert_eq!(
        visible(&game, p, aura).attached_to,
        Some(visible(&game, p, target_creature).reference)
    );
}

#[test]
fn ambush_can_temporarily_strengthen_an_opposing_creature() {
    let p = Player::P1;
    let mut game = scenario(p);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, p, "You're Ambushed on the Road", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseMode { mode: 1 });
    act(&mut game, target(enemy));
    finish_announcement(&mut game);
    settle(&mut game);
    assert_eq!(
        (
            visible(&game, p, enemy).power,
            visible(&game, p, enemy).toughness
        ),
        (3, 5)
    );
    next_main(&mut game, p.other());
    assert_eq!(
        (
            visible(&game, p, enemy).power,
            visible(&game, p, enemy).toughness
        ),
        (2, 2)
    );
}

#[test]
fn cleric_class_reanimates_before_measuring_toughness_then_targets_for_the_gain_event() {
    let p = Player::P0;
    let mut game = scenario(p);
    let class = put(&mut game, p, "Cleric Class", Zone::Hand);
    let dragon = put(&mut game, p, "Shivan Dragon", Zone::Battlefield);
    let subject = put(&mut game, p, "Dragon's Disciple", Zone::Graveyard);
    let foreign = put(&mut game, p.other(), "Dragon's Disciple", Zone::Graveyard);
    cast(&mut game, class, None);
    settle(&mut game);
    act(&mut game, activate(class, 0));
    finish_announcement(&mut game);
    settle(&mut game);
    act(&mut game, activate(class, 1));
    finish_announcement(&mut game);
    advance_to(&mut game, &target(subject));
    reject(&mut game, target(foreign));
    act(&mut game, target(subject));
    finish_announcement(&mut game);
    let entry = Action::ChooseEntryBehold { object: None };
    advance_to(&mut game, &entry);
    act(&mut game, entry);
    advance_to(&mut game, &target(dragon));
    act(&mut game, target(dragon));
    settle(&mut game);
    let returned = visible(&game, p, subject);
    assert_eq!((returned.zone, returned.toughness), (Zone::Battlefield, 4));
    assert_eq!(returned.counters.get(CounterKind::PlusOne), 1);
    assert_eq!(game.observe(p).players[p.index()].life, 25);
    assert_eq!(
        visible(&game, p, dragon).counters.get(CounterKind::PlusOne),
        1
    );
    assert_eq!(visible(&game, p, foreign).zone, Zone::Graveyard);
}

#[test]
fn a_retreat_in_response_prevents_the_grasps_draw_and_its_power_change() {
    let p = Player::P1;
    let mut game = scenario(p);
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let own = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let grasp = put(&mut game, p, "Shocking Grasp", Zone::Hand);
    let retreat = put(
        &mut game,
        p.other(),
        "You're Ambushed on the Road",
        Zone::Hand,
    );
    cast(&mut game, grasp, Some(Target::Card(enemy)));
    let mut unanswered = game.clone();
    settle(&mut unanswered);
    assert_eq!(visible(&unanswered, p, enemy).power, 1);
    assert_eq!(
        unanswered.observe(p).players[p.index()].cards_drawn_this_turn,
        1
    );
    next_main(&mut unanswered, p.other());
    assert_eq!(visible(&unanswered, p, enemy).power, 3);

    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: retreat });
    act(&mut game, Action::ChooseMode { mode: 0 });
    reject(&mut game, target(own));
    act(&mut game, target(enemy));
    finish_announcement(&mut game);
    settle(&mut game);
    assert_eq!(visible(&game, p.other(), enemy).zone, Zone::Hand);
    assert_eq!(visible(&game, p, grasp).zone, Zone::Graveyard);
    assert_eq!(game.observe(p).players[p.index()].cards_drawn_this_turn, 0);
}

#[test]
fn rally_keeps_its_second_reward_when_the_first_target_leaves() {
    let p = Player::P0;
    let mut game = scenario(p);
    let first = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let rally = put(&mut game, p, "Rally Maneuver", Zone::Hand);
    let bounce = put(&mut game, p, "Unsummon", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: rally });
    act(&mut game, target(first));
    reject(&mut game, target(first));
    let mut single = game.clone();
    act(&mut single, Action::FinishTargets);
    finish_announcement(&mut single);
    settle(&mut single);
    let a = visible(&single, p, first);
    assert_eq!((a.power, a.toughness), (4, 2));
    assert!(a.keywords.contains(Keywords::FIRST_STRIKE));
    assert!(
        !visible(&single, p, second)
            .keywords
            .contains(Keywords::LIFELINK)
    );

    act(&mut game, target(second));
    finish_announcement(&mut game);
    cast(&mut game, bounce, Some(Target::Card(first)));
    settle(&mut game);
    let b = visible(&game, p, second);
    assert_eq!((b.power, b.toughness), (2, 4));
    assert!(b.keywords.contains(Keywords::LIFELINK));
    assert!(!b.keywords.contains(Keywords::FIRST_STRIKE));
    next_main(&mut game, p.other());
    assert!(
        !visible(&game, p, second)
            .keywords
            .contains(Keywords::LIFELINK)
    );
}

#[test]
fn the_dragons_keep_their_own_targets_and_skip_exactly_one_untap() {
    let p = Player::P1;
    for (name, taps_itself) in [("White Dragon", false), ("Dragon Turtle", true)] {
        let mut game = scenario(p);
        let friend = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        let source = put(&mut game, p, name, Zone::Hand);
        cast(&mut game, source, None);
        pass_pair(&mut game);
        reject(&mut game, target(friend));
        if taps_itself {
            let mut optional = game.clone();
            act(&mut optional, Action::FinishTargets);
            settle(&mut optional);
            assert!(visible(&optional, p, source).tapped);
            assert!(!visible(&optional, p, enemy).tapped);
        }
        act(&mut game, target(enemy));
        finish_announcement(&mut game);
        settle(&mut game);
        assert_eq!(visible(&game, p, source).tapped, taps_itself);
        assert!(visible(&game, p, enemy).tapped);
        next_main(&mut game, p.other());
        assert!(visible(&game, p, enemy).tapped);
        next_main(&mut game, p);
        assert_eq!(visible(&game, p, source).tapped, taps_itself);
        next_main(&mut game, p.other());
        assert!(!visible(&game, p, enemy).tapped);
        next_main(&mut game, p);
        assert!(!visible(&game, p, source).tapped);
    }
}

#[test]
fn optional_blue_dragon_targets_keep_their_own_magnitudes_and_next_turn_deadline() {
    let p = Player::P0;
    let mut game = scenario(p);
    let [own, first, last] = [p, p.other(), p.other()]
        .map(|owner| put(&mut game, owner, "Hill Giant", Zone::Battlefield));
    let dragon = put(&mut game, p, "Blue Dragon", Zone::Hand);
    cast(&mut game, dragon, None);
    pass_pair(&mut game);
    reject(&mut game, target(own));
    act(&mut game, target(first));
    reject(&mut game, target(first));
    for skip in [false, true] {
        let mut branch = game.clone();
        if skip {
            act(&mut branch, Action::FinishTargets);
        } else {
            act(&mut branch, target(own));
            reject(&mut branch, target(own));
        }
        reject(&mut branch, target(first));
        act(&mut branch, target(last));
        settle(&mut branch);
        let powers = |game: &Game| [first, own, last].map(|id| visible(game, p, id).power);
        assert_eq!(powers(&branch), [0, if skip { 3 } else { 1 }, 2]);
        next_main(&mut branch, p.other());
        assert_eq!(powers(&branch), [0, if skip { 3 } else { 1 }, 2]);
        next_main(&mut branch, p);
        assert_eq!(powers(&branch), [3, 3, 3]);
    }
}

#[test]
fn pegasi_can_lend_flying_across_the_table_and_air_cult_excludes_itself() {
    let p = Player::P1;
    let mut game = scenario(p);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let pegasus = put(&mut game, p, "Arborea Pegasus", Zone::Hand);
    cast(&mut game, pegasus, None);
    pass_pair(&mut game);
    act(&mut game, target(enemy));
    settle(&mut game);
    let flyer = visible(&game, p, enemy);
    assert_eq!((flyer.power, flyer.toughness), (3, 3));
    assert!(flyer.keywords.contains(Keywords::FLYING));
    let source = put(&mut game, p, "Air-Cult Elemental", Zone::Hand);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    reject(&mut game, target(source));
    let mut decline = game.clone();
    act(&mut decline, Action::FinishTargets);
    settle(&mut decline);
    next_main(&mut decline, p.other());
    assert!(
        !visible(&decline, p, enemy)
            .keywords
            .contains(Keywords::FLYING)
    );
    act(&mut game, target(enemy));
    settle(&mut game);
    assert_eq!(visible(&game, p.other(), enemy).zone, Zone::Hand);
}

#[test]
fn separate_life_gain_events_put_one_counter_each_on_the_unicorn() {
    let p = Player::P0;
    let mut game = scenario(p);
    let unicorn = put(&mut game, p, "Celestial Unicorn", Zone::Battlefield);
    let class = put(&mut game, p, "Cleric Class", Zone::Hand);
    cast(&mut game, class, None);
    settle(&mut game);
    let priest = put(&mut game, p, "Priest of Ancient Lore", Zone::Hand);
    cast(&mut game, priest, None);
    settle(&mut game);
    let after_priest = game.observe(p).players[p.index()].clone();
    assert_eq!(
        (after_priest.life, after_priest.cards_drawn_this_turn),
        (22, 1)
    );
    assert_eq!(
        visible(&game, p, unicorn)
            .counters
            .get(CounterKind::PlusOne),
        1
    );
    let potion = put(&mut game, p, "Potion of Healing", Zone::Hand);
    cast(&mut game, potion, None);
    settle(&mut game);
    assert_eq!(game.observe(p).players[p.index()].cards_drawn_this_turn, 2);
    act(&mut game, activate(potion, 0));
    finish_announcement(&mut game);
    assert_eq!(visible(&game, p, potion).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.observe(p).players[p.index()].life, 26);
    assert_eq!(
        visible(&game, p, unicorn)
            .counters
            .get(CounterKind::PlusOne),
        2
    );
}

#[test]
fn flumph_uses_damage_received_and_both_players_draw_from_the_same_trigger() {
    let p = Player::P1;
    let mut game = scenario(p);
    let flumph = put(&mut game, p, "Flumph", Zone::Battlefield);
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(flumph)));
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    settle(&mut game);
    let players = game.observe(p).players;
    assert_eq!(players.map(|player| player.cards_drawn_this_turn), [1, 1]);
    assert!(
        visible(&game, p, flumph)
            .keywords
            .contains(Keywords::DEFENDER.union(Keywords::FLYING))
    );
}

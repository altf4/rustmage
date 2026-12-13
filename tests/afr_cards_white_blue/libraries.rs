use super::*;
use crate::support::{act, cast, choose, put, reject, scenario, settle};
use rustmage::{CounterKind, Keywords, LibraryDestination, Zone};

fn allow_search(game: &mut Game, card: CardId) {
    let select = Action::ChooseSearch { card };
    for _ in 0..12 {
        if game.legal_actions().contains(&select) {
            return;
        }
        choose(game, |a| {
            matches!(
                a,
                Action::Pass | Action::PutTrigger { .. } | Action::ChooseOptional { accept: true }
            )
        });
    }
    panic!("eligible search result never became selectable");
}

fn finish_search(game: &mut Game, card: CardId) {
    act(game, Action::ChooseSearch { card });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(game, Action::FinishSearch);
    }
    settle(game);
}

#[test]
fn moon_blessed_cleric_puts_the_chosen_enchantment_above_the_shuffled_library() {
    let p = Player::P0;
    let mut game = scenario(p);
    let found = put(&mut game, p, "Wizard Class", Zone::Library);
    let land = put(&mut game, p, "Island", Zone::Library);
    let cleric = put(&mut game, p, "Moon-Blessed Cleric", Zone::Hand);
    cast(&mut game, cleric, None);
    allow_search(&mut game, found);
    assert!(game.observe(p.other()).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: land });
    let mut miss = game.clone();
    act(&mut miss, Action::FinishSearch);
    settle(&mut miss);
    assert_eq!(miss.observe(p).players[p.index()].hand_count, 0);
    finish_search(&mut game, found);
    assert_eq!(game.observe(p).players[p.index()].hand_count, 0);
    next_main(&mut game, p.other());
    next_main(&mut game, p);
    assert_eq!(visible(&game, p, found).zone, Zone::Hand);
}

#[test]
fn warhound_only_searches_when_behind_and_its_plains_enters_tapped() {
    let p = Player::P1;
    let mut root = scenario(p);
    let plains = put(&mut root, p, "Plains", Zone::Library);
    let island = put(&mut root, p, "Island", Zone::Library);
    let hound = put(&mut root, p, "Loyal Warhound", Zone::Hand);
    let mut level = root.clone();
    cast(&mut level, hound, None);
    settle(&mut level);
    assert!(
        visible(&level, p, hound)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    assert_eq!(level.observe(p).players[p.index()].library_count, 10);
    put(&mut root, p.other(), "Forest", Zone::Battlefield);
    cast(&mut root, hound, None);
    allow_search(&mut root, plains);
    reject(&mut root, Action::ChooseSearch { card: island });
    finish_search(&mut root, plains);
    let found = visible(&root, p, plains);
    assert_eq!((found.zone, found.tapped), (Zone::Battlefield, true));
    assert_eq!(root.observe(p).players[p.index()].library_count, 9);
}

#[test]
fn smith_can_reveal_the_raven_then_one_of_two_artifact_arrivals_puts_a_counter_on_smith() {
    let p = Player::P0;
    let mut game = scenario(p);
    let raven = put(&mut game, p, "Silver Raven", Zone::Library);
    let wrong = put(&mut game, p, "Hill Giant", Zone::Library);
    let smith = put(&mut game, p, "Ingenious Smith", Zone::Hand);
    let equipment = put(&mut game, p, "+2 Mace", Zone::Hand);
    cast(&mut game, smith, None);
    let select = Action::SelectLibrary { card: raven };
    advance_to(&mut game, &select);
    let choice = game.observe(p).library_selection.unwrap();
    assert_eq!(choice.remaining.len(), 4);
    assert!(game.observe(p.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: wrong });
    let mut decline = game.clone();
    act(&mut decline, Action::FinishLibrarySelection);
    settle(&mut decline);
    assert!(
        decline
            .observe(p)
            .objects
            .iter()
            .all(|o| o.id != raven || o.zone != Zone::Hand)
    );
    act(&mut game, select);
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert_eq!(visible(&game, p, raven).zone, Zone::Hand);
    cast(&mut game, raven, None);
    let mut saw_scry = false;
    for _ in 0..24 {
        let view = game.observe(p);
        if view.stack.is_empty() && view.decision == "priority" {
            break;
        }
        if let Some(choice) = view.library_choice {
            assert!(!saw_scry);
            assert_eq!(choice.remaining.len(), 1);
            assert!(game.observe(p.other()).library_choice.is_none());
            act(
                &mut game,
                Action::ArrangeLibrary {
                    card: choice.remaining[0].id,
                    destination: LibraryDestination::Top,
                },
            );
            saw_scry = true;
        } else {
            choose(&mut game, |a| {
                matches!(a, Action::PutTrigger { .. } | Action::Pass)
            });
        }
    }
    assert!(saw_scry);
    assert!(visible(&game, p, raven).keywords.contains(Keywords::FLYING));
    assert_eq!(
        visible(&game, p, smith).counters.get(CounterKind::PlusOne),
        1
    );
    cast(&mut game, equipment, None);
    settle(&mut game);
    assert_eq!(
        visible(&game, p, smith).counters.get(CounterKind::PlusOne),
        1
    );
}

#[test]
fn wizard_class_counts_real_draws_from_distinct_nonland_graveyard_values() {
    let p = Player::P0;
    let mut game = scenario(p);
    let class = put(&mut game, p, "Wizard Class", Zone::Hand);
    let insight = put(&mut game, p, "Sudden Insight", Zone::Hand);
    let friendly = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    for dead in ["Forest", "Mox Jasper", "Shock", "Unsummon", "Grizzly Bears"] {
        put(&mut game, p, dead, Zone::Graveyard);
    }
    put(&mut game, p.other(), "Shivan Dragon", Zone::Graveyard);
    cast(&mut game, class, None);
    settle(&mut game);
    assert!(game.observe(p).players[p.index()].no_maximum_hand_size);
    reject(&mut game, activate(class, 1));
    for slot in 0..=1 {
        act(&mut game, activate(class, slot));
        finish_announcement(&mut game);
        settle(&mut game);
        assert_eq!(visible(&game, p, class).class_level, Some(slot as u8 + 2));
        assert_eq!(game.observe(p).players[p.index()].cards_drawn_this_turn, 2);
    }
    cast(&mut game, insight, None);
    let mut targets = 0;
    for _ in 0..36 {
        let view = game.observe(p);
        if view.stack.is_empty() && view.decision == "priority" {
            break;
        }
        if game.legal_actions().contains(&target(friendly)) {
            reject(&mut game, target(enemy));
            act(&mut game, target(friendly));
            targets += 1;
        } else {
            choose(&mut game, |a| {
                matches!(a, Action::Pass | Action::PutTrigger { .. })
            });
        }
    }
    assert_eq!(targets, 3);
    assert_eq!(game.observe(p).players[p.index()].cards_drawn_this_turn, 5);
    assert_eq!(
        visible(&game, p, friendly)
            .counters
            .get(CounterKind::PlusOne),
        3
    );
}

#[test]
fn tasha_exiles_only_the_opposing_prefix_through_twenty_and_handles_a_short_library() {
    let p = Player::P0;
    for short in [false, true] {
        let mut game = scenario(p);
        let other = p.other();
        let deep = put(&mut game, other, "Grizzly Bears", Zone::Library);
        let mut named = Vec::new();
        if !short {
            for name in [
                "Hill Giant",
                "Shivan Dragon",
                "Hill Giant",
                "Shivan Dragon",
                "Forest",
            ] {
                named.push(put(&mut game, other, name, Zone::Library));
            }
        }
        let spell = put(&mut game, p, "Tasha's Hideous Laughter", Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
        let view = game.observe(p);
        assert_eq!(view.players[p.index()].library_count, 8);
        assert_eq!(
            view.players[other.index()].library_count,
            if short { 0 } else { 9 }
        );
        assert!(game.outcome().is_none());
        if short {
            assert_eq!(visible(&game, p, deep).zone, Zone::Exile);
        }
        for card in named {
            assert_eq!(visible(&game, p, card).zone, Zone::Exile);
            assert_eq!(visible(&game, other, card).zone, Zone::Exile);
        }
        let exiled = view
            .objects
            .iter()
            .filter(|o| o.owner == other && o.zone == Zone::Exile)
            .count();
        assert_eq!(exiled, if short { 9 } else { 5 });
    }
}

#[test]
fn split_the_party_returns_the_casters_selection_simultaneously_past_creature_ward() {
    let p = Player::P1;
    let mut game = scenario(p);
    let sources = ["Rimeshield Frost Giant", "Hill Giant", "Grizzly Bears"]
        .map(|n| put(&mut game, p.other(), n, Zone::Battlefield));
    let land = put(&mut game, p.other(), "Island", Zone::Battlefield);
    let own = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, p, "Split the Party", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(p.other())));
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(p));
    let choose = |id| Action::ChooseEffectObject {
        object: visible(&game, p, id).reference,
    };
    let [wrong1, wrong2, first, second] = [land, own, sources[0], sources[2]].map(choose);
    reject(&mut game, wrong1);
    reject(&mut game, wrong2);
    act(&mut game, first.clone());
    reject(&mut game, first);
    assert_eq!(visible(&game, p, sources[0]).zone, Zone::Battlefield);
    act(&mut game, second);
    settle(&mut game);
    for (index, &id) in sources.iter().enumerate() {
        assert_eq!(
            visible(&game, p.other(), id).zone,
            if index == 1 {
                Zone::Battlefield
            } else {
                Zone::Hand
            }
        );
    }
}

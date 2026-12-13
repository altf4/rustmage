use super::*;
use rustmage::{CastFace, LibraryDestination, ManaCost, PaidCastOrigin};

fn alternative(game: &Game, p: Player, card: CardId, mana: ManaCost) -> Action {
    Action::AnnouncePrintedManaAlternative {
        object: visible(game, p, card).reference,
        face: CastFace::Normal,
        cost: mana,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    }
}

#[test]
fn ingenious_mastery_distinguishes_normal_x_zero_from_identically_funded_alternative() {
    let p = Player::P1;
    let q = p.other();
    let mut root = scenario(p);
    let spell = put(&mut root, p, "Ingenious Mastery", Zone::Hand);
    let top = put(&mut root, q, "Hill Giant", Zone::Library);
    let second = put(&mut root, q, "Island", Zone::Library);
    let fixed = ManaCost {
        colored: [0, 1, 0, 0, 0, 0],
        generic: 2,
    };
    for (printed, x, draws) in [(false, 0, 0), (false, 3, 3), (true, 0, 3)] {
        let mut game = root.clone();
        let announcement = if printed {
            alternative(&game, p, spell, fixed)
        } else {
            Action::AnnounceCast { card: spell }
        };
        act(&mut game, announcement);
        if printed {
            reject(&mut game, Action::ChooseX { value: 1 });
        } else {
            act(&mut game, Action::ChooseX { value: x });
        }
        let mut mana = [0; 6];
        mana[1] = 1;
        mana[5] = 2 + x;
        act(&mut game, Action::PayCosts { payment: mana });
        passes(&mut game);
        if printed {
            assert_eq!(game.actor(), Some(q));
            assert!(game.observe(p).library_choice.is_none());
            let private = game.observe(q).library_choice.unwrap();
            assert_eq!(
                private.remaining.iter().map(|o| o.id).collect::<Vec<_>>(),
                [second, top]
            );
            assert_eq!(game.observe(p).players[p.index()].hand_count, 3);
            for (card, destination) in [
                (top, LibraryDestination::Top),
                (second, LibraryDestination::Bottom),
            ] {
                act(&mut game, Action::ArrangeLibrary { card, destination });
            }
        }
        settle(&mut game);
        let observed = game.observe(p);
        let treasures: Vec<_> = observed
            .objects
            .iter()
            .filter(|v| v.zone == Zone::Battlefield && v.card == Card::from_catalogue_id(5302))
            .collect();
        assert_eq!(treasures.len(), if printed { 2 } else { 0 });
        assert!(treasures.iter().all(|o| o.controller == q));
        assert_eq!(observed.players[p.index()].hand_count, draws);
        assert_eq!(observed.players[q.index()].hand_count, 0);
    }
}

#[test]
fn baleful_masterys_opponent_draw_depends_on_the_paid_route_and_a_still_legal_target() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    let bear = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut root, p, "Baleful Mastery", Zone::Hand);
    let bounce = put(&mut root, p, "Unsummon", Zone::Hand);
    let land = put(&mut root, q, "Swamp", Zone::Battlefield);
    let cheap = ManaCost {
        colored: [0, 0, 1, 0, 0, 0],
        generic: 1,
    };
    for printed in [false, true] {
        let mut game = root.clone();
        let announcement = if printed {
            alternative(&game, p, spell, cheap)
        } else {
            Action::AnnounceCast { card: spell }
        };
        act(&mut game, announcement);
        reject(&mut game, target(land));
        act(&mut game, target(bear));
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        let payment = [0, 0, 1, 0, 0, if printed { 1 } else { 3 }];
        if !printed {
            reject(
                &mut game,
                Action::PayCosts {
                    payment: [0, 0, 1, 0, 0, 1],
                },
            );
        }
        act(&mut game, Action::PayCosts { payment });
        let mut stale = game.clone();
        cast(&mut stale, bounce, Some(Target::Card(bear)));
        settle(&mut stale);
        assert_eq!(visible(&stale, p, bear).zone, Zone::Hand);
        assert_eq!(stale.observe(q).players[q.index()].hand_count, 0);
        settle(&mut game);
        assert_eq!(visible(&game, p, bear).zone, Zone::Exile);
        assert_eq!(
            game.observe(q).players[q.index()].hand_count,
            usize::from(printed)
        );
    }
}

#[test]
fn devastating_mastery_can_return_a_control_aura_and_the_borrowed_permanent_in_one_batch() {
    let q = Player::P1;
    let p = q.other();
    let mut root = scenario(q);
    put(&mut root, p, "High Fae Trickster", Zone::Battlefield);
    let borrowed = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let third = put(&mut root, q, "Goblin Piker", Zone::Battlefield);
    let land = put(&mut root, q, "Forest", Zone::Battlefield);
    let aura = put(&mut root, q, "Confiscate", Zone::Hand);
    let spell = put(&mut root, p, "Devastating Mastery", Zone::Hand);
    cast(&mut root, aura, Some(Target::Card(borrowed)));
    settle(&mut root);
    assert_eq!(visible(&root, q, borrowed).controller, q);
    act(&mut root, Action::Pass);
    let mut full = root.clone();
    cast(&mut full, spell, None);
    settle(&mut full);
    for id in [aura, borrowed, third] {
        assert_eq!(visible(&full, p, id).zone, Zone::Graveyard);
    }
    assert_eq!(visible(&full, p, land).zone, Zone::Battlefield);
    let cheap = ManaCost {
        colored: [2, 0, 0, 0, 0, 0],
        generic: 2,
    };
    let begin = alternative(&root, p, spell, cheap);
    act(&mut root, begin);
    act(
        &mut root,
        Action::PayCosts {
            payment: [2, 0, 0, 0, 0, 2],
        },
    );
    passes(&mut root);
    // Follow only the opponent's optional count decisions and this exact ordered pair.
    // A single-permanent return followed by another return loses the second choice.
    let mut candidates = vec![(root, 0)];
    let mut finished = false;
    for _ in 0..8 {
        let mut next = Vec::new();
        for (game, count) in candidates {
            let observed = game.observe(q);
            if observed.decision == "priority" {
                if count == 2 {
                    assert_eq!(visible(&game, q, aura).zone, Zone::Hand);
                    assert_eq!(visible(&game, p, borrowed).zone, Zone::Hand);
                    assert_eq!(visible(&game, q, third).zone, Zone::Graveyard);
                    assert_eq!(visible(&game, q, land).zone, Zone::Battlefield);
                    finished = true;
                }
                continue;
            }
            assert_eq!(game.actor(), Some(q));
            for action in game.legal_actions() {
                let new_count = match action {
                    Action::ChooseEffectObject { object } if count == 0 && object.card == aura => 1,
                    Action::ChooseEffectObject { object }
                        if count == 1 && object.card == borrowed =>
                    {
                        2
                    }
                    Action::ChooseOptional { .. }
                    | Action::FinishEffectChoice
                    | Action::DeclineEffectPayment => count,
                    _ => continue,
                };
                let mut child = game.clone();
                act(&mut child, action);
                if new_count == 1 && visible(&child, q, aura).zone != Zone::Battlefield {
                    continue;
                }
                next.push((child, new_count));
            }
        }
        candidates = next;
        if finished || candidates.is_empty() {
            break;
        }
    }
    assert!(
        finished,
        "the two borrowed permanents must remain selectable together"
    );
}

#[test]
fn show_counts_a_later_instant_but_excludes_the_other_players_spell() {
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let first = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, q, "Goblin Piker", Zone::Battlefield);
    let show = put(&mut game, p, "Show of Confidence", Zone::Hand);
    let ours = put(&mut game, p, "Shock", Zone::Hand);
    let theirs = put(&mut game, q, "Shock", Zone::Hand);
    cast(&mut game, show, Some(Target::Card(first)));
    let mut no_responses = game.clone();
    settle(&mut no_responses);
    assert_eq!(
        visible(&no_responses, p, first)
            .counters
            .get(CounterKind::PlusOne),
        1
    );
    cast(&mut game, ours, Some(Target::Player(q)));
    act(&mut game, Action::Pass);
    cast(&mut game, theirs, Some(Target::Player(p)));
    for _ in 0..16 {
        if game.observe(p).retarget.is_some() {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.observe(p).retarget.unwrap().remaining_copies, 0);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(second),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    for id in [first, second] {
        let creature = visible(&game, p, id);
        assert_eq!(creature.counters.get(CounterKind::PlusOne), 1);
        assert!(creature.keywords.contains(Keywords::VIGILANCE));
    }
    next_main(&mut game, q);
    for id in [first, second] {
        assert!(!visible(&game, p, id).keywords.contains(Keywords::VIGILANCE));
    }
}

#[test]
fn plumb_sacrifices_are_paid_once_and_each_copy_fires_the_right_players_magecraft() {
    let p = Player::P1;
    let q = p.other();
    for name in [
        "Clever Lumimancer",
        "Eager First-Year",
        "Leonin Lightscribe",
        "Archmage Emeritus",
        "Mage Hunter",
        "Professor Onyx",
        "Sedgemoor Witch",
    ] {
        let mut game = scenario(p);
        let seat = if name == "Mage Hunter" { q } else { p };
        let observer = if name == "Professor Onyx" {
            let walker = put(&mut game, p, name, Zone::Hand);
            cast(&mut game, walker, None);
            settle(&mut game);
            assert_eq!(
                visible(&game, p, walker).counters.get(CounterKind::Loyalty),
                5
            );
            walker
        } else {
            put(&mut game, seat, name, Zone::Battlefield)
        };
        let bystander = put(&mut game, p, "Hill Giant", Zone::Battlefield);
        let other = put(&mut game, q, "Hill Giant", Zone::Battlefield);
        let fuel =
            ["Goblin Piker", "Grizzly Bears"].map(|n| put(&mut game, p, n, Zone::Battlefield));
        let spell = put(&mut game, p, "Plumb the Forbidden", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        let forbidden = visible(&game, p, other).reference;
        reject(
            &mut game,
            Action::ChooseAdditionalCost { object: forbidden },
        );
        let mut zero = game.clone();
        act(&mut zero, Action::FinishAdditionalCostGroup);
        pay(&mut zero);
        resolve_triggers(&mut zero, p);
        assert_eq!(
            zero.observe(p).players[p.index()].cards_drawn_this_turn,
            if name == "Archmage Emeritus" { 2 } else { 1 }
        );
        for id in fuel {
            let object = visible(&game, p, id).reference;
            act(&mut game, Action::ChooseAdditionalCost { object });
            reject(&mut game, Action::ChooseAdditionalCost { object });
        }
        act(&mut game, Action::FinishAdditionalCostGroup);
        pay(&mut game);
        for id in fuel {
            assert_eq!(visible(&game, p, id).zone, Zone::Graveyard);
        }
        resolve_triggers(&mut game, p);
        let view = game.observe(p);
        assert_eq!(
            view.players[p.index()].spells_cast_this_turn,
            if name == "Professor Onyx" { 2 } else { 1 }
        );
        assert_eq!(
            view.players[p.index()].cards_drawn_this_turn,
            if name == "Archmage Emeritus" { 6 } else { 3 },
            "{name}"
        );
        assert_eq!(
            view.players[p.index()].life,
            match name {
                "Mage Hunter" => 14,
                "Professor Onyx" => 23,
                _ => 17,
            },
            "{name}"
        );
        assert_eq!(
            view.players[q.index()].life,
            if name == "Professor Onyx" { 14 } else { 20 }
        );
        let creature = visible(&game, p, observer);
        match name {
            "Clever Lumimancer" => assert_eq!((creature.power, creature.toughness), (6, 7)),
            "Eager First-Year" => assert_eq!((creature.power, creature.toughness), (5, 2)),
            "Leonin Lightscribe" => {
                assert_eq!((creature.power, creature.toughness), (5, 5));
                assert_eq!(visible(&game, p, bystander).power, 6);
                assert_eq!(visible(&game, p, other).power, 3);
            }
            "Sedgemoor Witch" => {
                assert!(creature.keywords.contains(Keywords::MENACE));
                let pests: Vec<_> = view
                    .objects
                    .iter()
                    .filter(|o| {
                        o.card == Card::from_catalogue_id(8985) && o.zone == Zone::Battlefield
                    })
                    .collect();
                assert_eq!(pests.len(), 3);
                assert!(pests.iter().all(|o| o.controller == p
                    && o.colors == 20
                    && (o.power, o.toughness) == (1, 1)));
            }
            _ => (),
        }
    }
}

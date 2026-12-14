use crate::{support::*, until};
use rustmage_core::{cards::*, engine::*};

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}
fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn token_count(g: &Game, p: Player, model: Card) -> usize {
    g.observe(p)
        .objects
        .iter()
        .filter(|o| {
            o.zone == Zone::Battlefield && o.controller == p && o.is_token() && o.card == model
        })
        .count()
}
fn scry(g: &mut Game, n: usize) {
    let p = g.actor().unwrap();
    let view = g.observe(p).library_choice.unwrap();
    assert_eq!(view.remaining.len(), n);
    for card in view.remaining {
        act(
            g,
            Action::ArrangeLibrary {
                card: card.id,
                destination: LibraryDestination::Top,
            },
        );
    }
}

#[test]
fn thought_thief_privately_keeps_or_buries_the_top_of_either_players_library() {
    let p = Player::P1;
    for owner in [p, p.other()] {
        let mut game = scenario(p);
        put(&mut game, p, "The Water Crystal", Zone::Battlefield);
        let under = put(&mut game, owner, "Island", Zone::Library);
        let top = put(&mut game, owner, "Opt", Zone::Library);
        let exact = game.object_ref(top);
        let thief = put(&mut game, p, "Draugr Thought-Thief", Zone::Hand);
        cast(&mut game, thief, None);
        pass_pair(&mut game);
        let creature_target = target(thief);
        reject(&mut game, creature_target);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(owner),
            },
        );
        pass_pair(&mut game);
        assert_eq!(stats(&game, thief), (3, 2));
        assert_eq!(game.actor(), Some(p));
        assert_eq!(
            game.observe(p).library_selection.unwrap().candidates,
            [exact]
        );
        assert!(game.observe(p.other()).library_selection.is_none());
        assert!(game.observe(p.other()).known_library_top[owner.index()].is_none());
        reject(&mut game, Action::SelectLibrary { card: under });

        let mut kept = game.clone();
        act(&mut kept, Action::FinishLibrarySelection);
        settle(&mut kept);
        assert_eq!(kept.state.players[owner.index()].library.last(), Some(&top));
        assert_eq!(kept.visible_library_top(p, owner), Some(exact));
        let seen = kept.observe(p).known_library_top[owner.index()].unwrap();
        assert_eq!(seen.card, game.object_view(top).card);
        assert_eq!(
            seen.object,
            if p == owner {
                exact
            } else {
                RevealedLibraryCard::FACE_ONLY
            }
        );
        assert_eq!(kept.visible_library_top(p.other(), owner), None);
        assert!(kept.observe(p.other()).known_library_top[owner.index()].is_none());

        let before = game.state.players[owner.index()].library.len();
        act(&mut game, Action::SelectLibrary { card: top });
        act(&mut game, Action::FinishLibrarySelection);
        settle(&mut game);
        assert_eq!(
            (game.object_view(top).zone, game.object_view(top).owner),
            (Zone::Graveyard, owner)
        );
        assert_eq!(game.state.players[owner.index()].library.len(), before - 1);
        assert_eq!(
            game.state.players[owner.index()].library.last(),
            Some(&under)
        );
    }
}
#[test]
fn the_flash_creatures_obey_their_entry_conditions_and_charger_changes_only_the_special_action() {
    let q = Player::P0;
    let p = q.other();
    let mut g = scenario(q);
    let giant = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let intruder = put(&mut g, p, "Brinebarrow Intruder", Zone::Hand);
    let invader = put(&mut g, p, "Undersea Invader", Zone::Hand);
    let charger = put(&mut g, p, "Cosmos Charger", Zone::Hand);
    let card = put(&mut g, p, "Saw It Coming", Zone::Hand);
    act(&mut g, Action::Pass);
    let special = Action::AnnounceForetell {
        object: g.object_ref(card),
    };
    reject(&mut g, special.clone());
    let mut fork = g.clone();
    cast(&mut fork, intruder, None);
    pass_pair(&mut fork);
    reject(&mut fork, target(bear));
    act(&mut fork, target(giant));
    settle(&mut fork);
    assert_eq!(stats(&fork, giant), (1, 3));
    let mut tapped = g.clone();
    cast(&mut tapped, invader, None);
    settle(&mut tapped);
    assert_eq!(stats(&tapped, invader), (5, 6));
    assert!(tapped.object_view(invader).tapped);
    cast(&mut g, charger, None);
    settle(&mut g);
    assert!(g.object_view(charger).keywords.contains(Keywords::FLYING));
    if g.actor() != Some(p) {
        act(&mut g, Action::Pass);
    }
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut g, special);
    act(
        &mut g,
        Action::PayForetell {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    assert!(
        g.observe(q)
            .foretold_cards
            .iter()
            .any(|mark| mark.owner == p && mark.object.is_none())
    );
}
#[test]
fn a_changeling_operates_as_a_giant_and_a_wizard_but_never_doubles_the_arcanists_reduction() {
    let p = Player::P1;
    let mut g = scenario(p);
    let walker = put(&mut g, p, "Mistwalker", Zone::Battlefield);
    assert!(
        g.object_view(walker).has_subtype("Wizard") && g.object_view(walker).has_subtype("Giant")
    );
    assert!(g.object_view(walker).keywords.contains(Keywords::FLYING));
    let arcanist = put(&mut g, p, "Frostpyre Arcanist", Zone::Hand);
    let key = put(&mut g, p, "Opt", Zone::Library);
    let wrong = put(&mut g, p, "Unsummon", Zone::Library);
    put(&mut g, p, "Opt", Zone::Graveyard);
    put(&mut g, p.other(), "Unsummon", Zone::Graveyard);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 2];
    reject(&mut g, Action::AnnounceCast { card: arcanist });
    g.state.players[p.index()].mana[5] = 3;
    cast(&mut g, arcanist, None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    reject(&mut g, Action::ChooseSearch { card: wrong });
    act(&mut g, Action::ChooseSearch { card: key });
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert_eq!(g.object_view(key).zone, Zone::Hand);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    act(
        &mut g,
        Action::AnnounceActivate {
            card: walker,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, walker), (2, 3));
}
#[test]
fn the_hand_cast_summoner_returns_nonlands_except_for_giants_and_wizards_and_inga_counts_actual_deaths()
 {
    let p = Player::P0;
    let mut g = scenario(p);
    let giant = put(&mut g, p, "Cyclone Summoner", Zone::Hand);
    let wizard = put(&mut g, p.other(), "Mistwalker", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let gear = put(&mut g, p.other(), "Goldvein Pick", Zone::Battlefield);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    cast(&mut g, giant, None);
    settle(&mut g);
    for id in [giant, wizard, land] {
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
    }
    for id in [gear, bear] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
    for extra in [0, 2] {
        let mut g = scenario(p);
        let inga = put(&mut g, p, "Inga Rune-Eyes", Zone::Hand);
        for _ in 0..extra {
            put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        }
        cast(&mut g, inga, None);
        pass_pair(&mut g);
        pass_pair(&mut g);
        scry(&mut g, 3);
        settle(&mut g);
        let wrath = put(&mut g, p, "Doomskar", Zone::Hand);
        cast(&mut g, wrath, None);
        settle(&mut g);
        assert_eq!(g.object_view(inga).zone, Zone::Graveyard);
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            if extra == 2 { 3 } else { 0 }
        );
    }
}
#[test]
fn kinseekers_and_reflections_consult_a_shared_type_and_copy_only_the_matching_cast() {
    let p = Player::P0;
    for matching in [false, true] {
        let mut g = scenario(p);
        put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        put(
            &mut g,
            p,
            if matching { "Mistwalker" } else { "Hill Giant" },
            Zone::Battlefield,
        );
        let kin = put(&mut g, p, "Littjara Kinseekers", Zone::Hand);
        cast(&mut g, kin, None);
        pass_pair(&mut g);
        if matching {
            pass_pair(&mut g);
            scry(&mut g, 1);
        }
        settle(&mut g);
        assert_eq!(g.object_view(kin).counters.plus_one, u64::from(matching));
    }
    let mut g = scenario(p);
    let refraction = put(&mut g, p, "Reflections of Littjara", Zone::Hand);
    cast(&mut g, refraction, None);
    pass_pair(&mut g);
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::from_name("Bear").unwrap()),
        },
    );
    settle(&mut g);
    let other = put(&mut g, p, "Hill Giant", Zone::Hand);
    cast(&mut g, other, None);
    settle(&mut g);
    assert_eq!(token_count(&g, p, g.object_view(other).card), 0);
    let kind = put(&mut g, p, "Mistwalker", Zone::Hand);
    cast(&mut g, kind, None);
    settle(&mut g);
    assert_eq!(token_count(&g, p, g.object_view(kind).card), 1);
}
#[test]
fn planning_and_glimpse_privately_pick_one_card_then_use_the_right_remainder_and_cast_origin() {
    for name in ["Strategic Planning", "Glimpse the Cosmos"] {
        let p = Player::P1;
        let mut g = scenario(p);
        let glimpse = name == "Glimpse the Cosmos";
        let spell = put(
            &mut g,
            p,
            name,
            if glimpse { Zone::Graveyard } else { Zone::Hand },
        );
        let a = put(&mut g, p, "Hill Giant", Zone::Library);
        let b = put(&mut g, p, "Opt", Zone::Library);
        let c = put(&mut g, p, "Grizzly Bears", Zone::Library);
        if glimpse {
            g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
            let route = Action::AnnounceGraveyardAdditionalCosts { card: spell };
            reject(&mut g, route.clone());
            put(&mut g, p, "Mistwalker", Zone::Battlefield);
            act(&mut g, route);
            pay(&mut g);
        } else {
            cast(&mut g, spell, None);
        }
        pass_pair(&mut g);
        assert_eq!(
            g.observe(p)
                .library_selection
                .unwrap()
                .remaining
                .iter()
                .map(|o| o.id)
                .collect::<Vec<_>>(),
            [c, b, a]
        );
        assert!(g.observe(p.other()).library_selection.is_none());
        act(&mut g, Action::SelectLibrary { card: b });
        act(&mut g, Action::FinishLibrarySelection);
        if glimpse {
            act(&mut g, Action::OrderLibraryBottom { card: c });
            act(&mut g, Action::OrderLibraryBottom { card: a });
        }
        settle(&mut g);
        assert_eq!(g.object_view(b).zone, Zone::Hand);
        assert_eq!(
            g.object_view(spell).zone,
            if glimpse {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
        for id in [a, c] {
            assert_eq!(
                g.object_view(id).zone,
                if glimpse {
                    Zone::Library
                } else {
                    Zone::Graveyard
                }
            );
        }
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    }
}
#[test]
fn mystic_reflection_changes_next_entry_and_orvar_copies_only_another_target_or_opponent_caused_discard()
 {
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let legend = put(&mut g, p, "Orvar, the All-Form", Zone::Battlefield);
    let model = put(&mut g, q, "Grizzly Bears", Zone::Battlefield);
    let reflect = put(&mut g, p, "Mystic Reflection", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: reflect });
    reject(&mut g, target(legend));
    act(&mut g, target(model));
    pay(&mut g);
    settle(&mut g);
    let first = put(&mut g, p, "Hill Giant", Zone::Hand);
    let second = put(&mut g, p, "Hill Giant", Zone::Hand);
    cast(&mut g, first, None);
    settle(&mut g);
    cast(&mut g, second, None);
    settle(&mut g);
    assert_eq!(g.object_view(first).card, g.object_view(model).card);
    assert_ne!(g.object_view(second).card, g.object_view(model).card);
    let pump = put(&mut g, p, "Kaya's Onslaught", Zone::Hand);
    cast(&mut g, pump, Some(Target::Card(second)));
    pass_pair(&mut g);
    if g.legal_actions()
        .iter()
        .any(|a| matches!(a, Action::ChooseEffectObject { .. }))
    {
        let exact = g.object_ref(second);
        act(&mut g, Action::ChooseEffectObject { object: exact });
    }
    settle(&mut g);
    assert_eq!(token_count(&g, p, g.object_view(second).card), 1);
    let mut g = scenario(q);
    let discarded = put(&mut g, p, "Orvar, the All-Form", Zone::Hand);
    put(&mut g, p, "Plains", Zone::Hand);
    let rat = put(&mut g, q, "Burglar Rat", Zone::Hand);
    cast(&mut g, rat, None);
    until(&mut g, |g| {
        g.legal_actions()
            .contains(&Action::Discard { card: discarded })
    });
    act(&mut g, Action::Discard { card: discarded });
    until(&mut g, |g| g.legal_actions().contains(&target(rat)));
    act(&mut g, target(rat));
    settle(&mut g);
    assert_eq!(token_count(&g, p, g.object_view(rat).card), 1);
}
#[test]
fn run_ashore_checks_both_nonland_target_groups_and_the_cards_owner_takes_the_library_decision() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Run Ashore", Zone::Hand);
    let owner = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    for mode in [0, 1, 2] {
        let mut branch = g.clone();
        act(&mut branch, Action::AnnounceCast { card: spell });
        act(&mut branch, Action::ChooseMode { mode });
        reject(&mut branch, target(land));
        act(&mut branch, target(owner));
        if mode == 2 {
            act(&mut branch, target(other));
        }
        pay(&mut branch);
        pass_pair(&mut branch);
        if mode != 1 {
            assert_eq!(branch.actor(), Some(q));
            let r = branch.object_ref(owner);
            act(
                &mut branch,
                Action::ChooseLibraryDestination {
                    object: r,
                    destination: LibraryDestination::Bottom,
                },
            );
        }
        settle(&mut branch);
        assert_eq!(
            branch.object_view(owner).zone,
            if mode == 1 { Zone::Hand } else { Zone::Library }
        );
        assert_eq!(
            branch.object_view(other).zone,
            if mode == 2 {
                Zone::Hand
            } else {
                Zone::Battlefield
            }
        );
    }
}

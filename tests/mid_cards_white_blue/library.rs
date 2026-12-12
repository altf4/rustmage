use super::*;
#[test]
fn delver_privately_looks_and_transforms_only_when_it_reveals_a_spell() {
    let p = Player::P0;
    let front = Card::from_name("Delver of Secrets").unwrap();
    let back = Card::from_name("Insectile Aberration").unwrap();
    for (card, matches) in [("Forest", false), ("Opt", true)] {
        let mut g = scenario(p);
        let id = spawn(&mut g, p, front, Zone::Battlefield);
        let top = put(&mut g, p, card, Zone::Library);
        g.begin_step(Step::Upkeep);
        g.prepare_triggers();
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert_eq!(
            g.observe(p).known_library_top[p.index()].unwrap().object,
            g.object_ref(top)
        );
        assert!(g.observe(p.other()).known_library_top[p.index()].is_none());
        let mut decline = g.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        settle(&mut decline);
        assert_eq!(decline.object_view(id).card, front);
        assert!(decline.observe(p.other()).last_library_reveal.is_none());
        act(&mut g, Action::ChooseOptional { accept: true });
        settle(&mut g);
        assert!(g.observe(p.other()).last_library_reveal.is_some());
        assert_eq!(g.object_view(id).card, if matches { back } else { front });
        assert_eq!(g.object_view(top).zone, Zone::Library);
        if matches {
            assert_eq!(stats(&g, id), (3, 2));
            assert!(g.keywords(id).contains(Keywords::FLYING));
        }
    }
}

#[test]
fn consider_and_otherworldly_gaze_arrange_real_cards() {
    let p = Player::P0;
    let mut g = scenario(p);
    let second = put(&mut g, p, "Plains", Zone::Library);
    let first = put(&mut g, p, "Swamp", Zone::Library);
    let consider = put(&mut g, p, "Consider", Zone::Hand);
    cast(&mut g, consider, None);
    resolve_top(&mut g);
    let mut keep = g.clone();
    act(
        &mut keep,
        Action::ArrangeLibrary {
            card: first,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut keep);
    assert_eq!(keep.object_view(first).zone, Zone::Hand);
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: first,
            destination: LibraryDestination::Graveyard,
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    assert_eq!(g.object_view(second).zone, Zone::Hand);
    assert!(g.state.players[0].scried_or_surveilled_this_turn);
    for grave in [false, true] {
        let mut g = scenario(p);
        let a = put(&mut g, p, "Mountain", Zone::Library);
        let b = put(&mut g, p, "Island", Zone::Library);
        let c = put(&mut g, p, "Plains", Zone::Library);
        let gaze = put(
            &mut g,
            p,
            "Otherworldly Gaze",
            if grave { Zone::Graveyard } else { Zone::Hand },
        );
        if grave {
            act(&mut g, Action::AnnounceFlashback { card: gaze });
            pay(&mut g);
        } else {
            cast(&mut g, gaze, None);
        }
        resolve_top(&mut g);
        for (card, destination) in [
            (b, LibraryDestination::Graveyard),
            (a, LibraryDestination::Top),
            (c, LibraryDestination::Top),
        ] {
            act(&mut g, Action::ArrangeLibrary { card, destination });
        }
        settle(&mut g);
        assert_eq!(g.object_view(b).zone, Zone::Graveyard);
        assert_eq!(g.state.players[0].library.last(), Some(&a));
        assert_eq!(
            g.object_view(gaze).zone,
            if grave { Zone::Exile } else { Zone::Graveyard }
        );
    }
}
#[test]
fn memory_deluge_sees_only_paid_mana_and_organ_hoarder_bins_the_remainder() {
    let p = Player::P1;
    for (name, grave, seen, take) in [
        ("Memory Deluge", false, 4, 2),
        ("Memory Deluge", true, 7, 2),
        ("Organ Hoarder", false, 3, 1),
    ] {
        let mut g = scenario(p);
        let owner = p.index();
        let pile = g.state.players[owner].library.clone();
        let id = put(
            &mut g,
            p,
            name,
            if grave { Zone::Graveyard } else { Zone::Hand },
        );
        if grave {
            act(&mut g, Action::AnnounceFlashback { card: id });
            pay(&mut g);
        } else {
            cast(&mut g, id, None);
        }
        resolve_top(&mut g);
        if name == "Organ Hoarder" {
            resolve_top(&mut g);
        }
        assert_eq!(
            g.observe(p).library_selection.unwrap().remaining.len(),
            seen
        );
        assert!(g.observe(p.other()).library_selection.is_none());
        let hidden = pile[pile.len() - seen - 1];
        reject(&mut g, Action::SelectLibrary { card: hidden });
        let snap = g.snapshot();
        let picks = &pile[pile.len() - seen..pile.len() - seen + take];
        for &card in picks {
            act(&mut g, Action::SelectLibrary { card });
        }
        if g.legal_actions().contains(&Action::FinishLibrarySelection) {
            act(&mut g, Action::FinishLibrarySelection);
        }
        settle(&mut g);
        for &card in picks {
            assert_eq!(g.object_view(card).zone, Zone::Hand);
        }
        assert_eq!(g.state.players[owner].cards_drawn_this_turn, 0);
        for card in &pile[pile.len() - seen + take..] {
            assert_eq!(
                g.object_view(*card).zone,
                if name == "Organ Hoarder" {
                    Zone::Graveyard
                } else {
                    Zone::Library
                }
            );
        }
        let final_state = g.snapshot();
        g.restore(&snap).unwrap();
        for &card in picks {
            let i = g
                .legal_actions()
                .iter()
                .position(|a| *a == Action::SelectLibrary { card })
                .unwrap();
            g.apply_index(p, g.revision(), i).unwrap();
        }
        if let Some(index) = g
            .legal_actions()
            .iter()
            .position(|a| matches!(a, Action::FinishLibrarySelection))
        {
            g.apply_index(p, g.revision(), index).unwrap();
        }
        settle(&mut g);
        assert_eq!(g.snapshot(), final_state);
    }
}
#[test]
fn phantom_carriage_searches_for_flashback_or_disturb() {
    let p = Player::P0;
    let mut g = scenario(p);
    let body = put(&mut g, p, "Phantom Carriage", Zone::Hand);
    let disturb = put(&mut g, p, "Beloved Beggar", Zone::Library);
    let flash = put(&mut g, p, "Otherworldly Gaze", Zone::Library);
    let other = put(&mut g, p, "Opt", Zone::Library);
    cast(&mut g, body, None);
    resolve_top(&mut g);
    resolve_top(&mut g);
    let mut skip = g.clone();
    act(&mut skip, Action::ChooseOptional { accept: false });
    settle(&mut skip);
    assert_eq!(skip.object_view(disturb).zone, Zone::Library);
    act(&mut g, Action::ChooseOptional { accept: true });
    reject(&mut g, Action::ChooseSearch { card: other });
    for card in [disturb, flash] {
        let mut pick = g.clone();
        act(&mut pick, Action::ChooseSearch { card });
        if pick.legal_actions().contains(&Action::FinishSearch) {
            act(&mut pick, Action::FinishSearch);
        }
        settle(&mut pick);
        assert_eq!(pick.object_view(card).zone, Zone::Graveyard);
        assert!(pick.keywords(body).contains(Keywords::FLYING));
    }
}
#[test]
fn shipwreck_sifters_rewards_both_disturb_and_kindred_spirit_discards() {
    let p = Player::P0;
    for (name, gain) in [
        ("Firdoch Core", true),
        ("Beloved Beggar", true),
        ("Bear Cub", false),
    ] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Shipwreck Sifters", Zone::Hand);
        let top = put(&mut g, p, name, Zone::Library);
        cast(&mut g, source, None);
        resolve_top(&mut g);
        resolve_top(&mut g);
        assert_eq!(g.object_view(top).zone, Zone::Hand);
        act(&mut g, Action::Discard { card: top });
        settle(&mut g);
        assert_eq!(g.object_view(top).zone, Zone::Graveyard);
        assert_eq!(
            g.counter_count(source, CounterKind::PlusOne),
            u64::from(gain)
        );
    }
}
#[test]
fn dissipate_and_devious_cover_up_exile_and_optionally_recycle() {
    let p = Player::P0;
    for name in ["Dissipate", "Devious Cover-Up"] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Bear Cub", Zone::Hand);
        let counter = put(&mut g, p.other(), name, Zone::Hand);
        let saved = put(&mut g, p.other(), "Forest", Zone::Graveyard);
        let wrong = put(&mut g, p, "Island", Zone::Graveyard);
        cast(&mut g, spell, None);
        if g.actor() != Some(p.other()) {
            act(&mut g, Action::Pass);
        }
        act(&mut g, Action::AnnounceCast { card: counter });
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Spell(spell),
            },
        );
        if name == "Devious Cover-Up" {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(wrong),
                },
            );
            target_card(&mut g, saved);
            act(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        if name == "Dissipate" {
            settle(&mut g);
            assert_eq!(g.object_view(spell).zone, Zone::Exile);
            continue;
        }
        resolve_top(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Exile);
        let mut decline = g.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        settle(&mut decline);
        assert_eq!(decline.object_view(saved).zone, Zone::Graveyard);
        act(&mut g, Action::ChooseOptional { accept: true });
        settle(&mut g);
        assert_eq!(g.object_view(saved).zone, Zone::Library);
    }
}
#[test]
fn fading_hope_scries_only_after_bouncing_small_creatures() {
    let p = Player::P0;
    for (name, scry) in [("Cathar Commando", true), ("Hill Giant", false)] {
        let mut g = scenario(p);
        let body = put(&mut g, p.other(), name, Zone::Battlefield);
        let spell = put(&mut g, p, "Fading Hope", Zone::Hand);
        let top = *g.state.players[0].library.last().unwrap();
        cast(&mut g, spell, Some(Target::Card(body)));
        let mut gone = g.clone();
        gone.move_object(body, Zone::Exile);
        settle(&mut gone);
        assert!(!gone.state.players[0].scried_or_surveilled_this_turn);
        resolve_top(&mut g);
        assert_eq!(g.object_view(body).zone, Zone::Hand);
        if scry {
            act(
                &mut g,
                Action::ArrangeLibrary {
                    card: top,
                    destination: LibraryDestination::Bottom,
                },
            );
        }
        settle(&mut g);
        assert_eq!(g.state.players[0].scried_or_surveilled_this_turn, scry);
    }
}

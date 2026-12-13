use super::*;
use rustmage::LibraryDestination;

#[test]
fn environmental_sciences_reveals_a_basic_land_and_gains_life_even_after_failing_to_find() {
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Environmental Sciences", Zone::Hand);
    let basic = put(&mut game, p, "Island", Zone::Library);
    let nonbasic = put(&mut game, p, "Evolving Wilds", Zone::Library);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Library);
    cast(&mut game, spell, None);
    passes(&mut game);
    assert_eq!(game.actor(), Some(p));
    reject(&mut game, Action::ChooseSearch { card: nonbasic });
    reject(&mut game, Action::ChooseSearch { card: creature });
    assert!(
        game.observe(p.other())
            .objects
            .iter()
            .all(|o| o.id != basic)
    );
    let before = game.snapshot();
    let choice = Action::ChooseSearch { card: basic };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &choice)
        .unwrap();
    let mut branch = game.clone();
    branch.apply_index(p, branch.revision(), index).unwrap();
    act(&mut game, choice);
    assert_eq!(branch.snapshot(), game.snapshot());
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(visible(&game, p, basic).zone, Zone::Hand);
    let other = game.observe(p.other());
    assert!(
        other
            .known_hand
            .contains(&visible(&game, p, basic).reference)
    );
    assert_eq!(other.players[p.index()].life, 22);
    branch.restore(&before).unwrap();
    act(&mut branch, Action::FinishSearch);
    settle(&mut branch);
    let view = branch.observe(p);
    assert_eq!(view.players[p.index()].hand_count, 0);
    assert_eq!(view.players[p.index()].life, 22);
    assert!(branch.observe(p.other()).known_hand.is_empty());
}

#[test]
fn two_counter_spells_keep_the_counters_after_their_distinct_keyword_expires() {
    for (spell_name, granted, other) in [
        ("Expanded Anatomy", Keywords::VIGILANCE, Keywords::LIFELINK),
        ("Essence Infusion", Keywords::LIFELINK, Keywords::VIGILANCE),
    ] {
        let p = Player::P0;
        let mut game = scenario(p);
        let bear = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
        let land = put(&mut game, p, "Forest", Zone::Battlefield);
        let spell = put(&mut game, p, spell_name, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        reject(&mut game, target(land));
        act(&mut game, target(bear));
        finish_targets(&mut game);
        settle(&mut game);
        let raised = visible(&game, p, bear);
        assert_eq!(raised.counters.get(CounterKind::PlusOne), 2, "{spell_name}");
        assert_eq!((raised.power, raised.toughness), (4, 4));
        assert!(raised.keywords.contains(granted), "{spell_name}");
        assert!(!raised.keywords.contains(other));
        next_main(&mut game, p.other());
        let expired = visible(&game, p, bear);
        assert!(!expired.keywords.contains(granted), "{spell_name}");
        assert_eq!(expired.counters.get(CounterKind::PlusOne), 2);
        assert_eq!((expired.power, expired.toughness), (4, 4));
    }
}

#[test]
fn compensation_for_exiling_a_stolen_permanent_goes_to_its_last_controller() {
    let p = Player::P0;
    for (name, token) in [
        ("Introduction to Annihilation", None),
        ("Reduce to Memory", Some(5472)),
        ("Resculpt", Some(8983)),
    ] {
        let mut game = scenario(p);
        let victim = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
        let land = put(&mut game, p, "Forest", Zone::Battlefield);
        let aura = put(&mut game, p, "Confiscate", Zone::Hand);
        let spell = put(&mut game, p, name, Zone::Hand);
        let rescue = put(&mut game, p, "Unsummon", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(victim)));
        settle(&mut game);
        assert_eq!(visible(&game, p, victim).controller, p);
        act(&mut game, Action::AnnounceCast { card: spell });
        reject(&mut game, target(land));
        act(&mut game, target(victim));
        finish_targets(&mut game);
        let mut stale = game.clone();
        cast(&mut stale, rescue, Some(Target::Card(victim)));
        settle(&mut stale);
        assert_eq!(visible(&stale, p.other(), victim).zone, Zone::Hand);
        assert!(stale.observe(p).objects.iter().all(|o| !o.is_token()));
        assert_eq!(stale.observe(p).players[p.index()].hand_count, 0);
        settle(&mut game);
        assert_eq!(visible(&game, p, victim).zone, Zone::Exile, "{name}");
        let observation = game.observe(p);
        let created: Vec<_> = observation
            .objects
            .iter()
            .filter(|o| o.is_token())
            .collect();
        if let Some(factory) = token {
            assert_eq!(created.len(), 1, "{name}");
            assert_eq!(created[0].card, Card::from_catalogue_id(factory));
            assert_eq!(created[0].controller, p);
            assert_eq!(observation.players[p.index()].hand_count, 1);
        } else {
            assert!(created.is_empty());
            assert_eq!(observation.players[p.index()].hand_count, 2);
        }
        assert_eq!(observation.players[p.other().index()].hand_count, 0);
    }
}

#[test]
fn introduction_to_prophecy_draws_from_the_arranged_library_after_a_private_two_card_look() {
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Introduction to Prophecy", Zone::Hand);
    let second = put(&mut game, p, "Island", Zone::Library);
    let top = put(&mut game, p, "Mountain", Zone::Library);
    cast(&mut game, spell, None);
    passes(&mut game);
    let view = game.observe(p).library_choice.unwrap();
    assert_eq!(
        view.remaining.iter().map(|o| o.id).collect::<Vec<_>>(),
        [top, second]
    );
    assert!(game.observe(p.other()).library_choice.is_none());
    let before = game.snapshot();
    for (bottom, keep) in [(top, second), (second, top)] {
        game.restore(&before).unwrap();
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: bottom,
                destination: LibraryDestination::Bottom,
            },
        );
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: keep,
                destination: LibraryDestination::Top,
            },
        );
        settle(&mut game);
        assert_eq!(visible(&game, p, keep).zone, Zone::Hand);
        assert_eq!(game.observe(p).players[p.index()].hand_count, 1);
        assert!(
            game.observe(p.other())
                .objects
                .iter()
                .all(|o| o.id != keep && o.id != bottom)
        );
    }
}

#[test]
fn mascot_exhibition_makes_the_three_distinct_factories_and_doubles_each_recipe() {
    let p = Player::P1;
    for (double, copies) in [(false, 1), (true, 2)] {
        let mut game = scenario(p);
        if double {
            put(&mut game, p, "Doubling Season", Zone::Battlefield);
        }
        let spell = put(&mut game, p, "Mascot Exhibition", Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
        let observed = game.observe(p.other());
        let tokens: Vec<_> = observed.objects.iter().filter(|o| o.is_token()).collect();
        assert_eq!(tokens.len(), copies * 3);
        for (id, name, colors, stats, flying) in [
            (8984, "Inkling", 5, (2, 1), true),
            (5472, "Spirit", 9, (3, 2), false),
            (8983, "Elemental", 10, (4, 4), false),
        ] {
            let matching: Vec<_> = tokens
                .iter()
                .filter(|o| o.card == Card::from_catalogue_id(id))
                .collect();
            assert_eq!(matching.len(), copies, "{name}");
            for creature in matching {
                assert_eq!(creature.controller, p);
                assert!(creature.has_subtype(name));
                assert_eq!(creature.colors, colors);
                assert_eq!((creature.power, creature.toughness), stats);
                assert_eq!(creature.keywords.contains(Keywords::FLYING), flying);
            }
        }
    }
}

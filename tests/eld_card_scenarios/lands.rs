//! ELD lands, including the difference between entering untapped and untapping later.
use crate::{common::*, iko_mana::assert_colors};

fn play(g: &mut Game, name: &str) -> CardId {
    let card = put(g, P0, name, Zone::Hand);
    branch(g, Action::PlayLand { card });
    card
}

#[test]
fn basics_duals_and_passage_keep_their_shared_mana_and_search_rules() {
    for (i, name) in ["Plains", "Island", "Swamp", "Mountain", "Forest"]
        .into_iter()
        .enumerate()
    {
        let mut g = scenario(P0);
        let id = play(&mut g, name);
        let o = g.object_view(id);
        assert!(!o.tapped && o.card.is_basic_land() && o.has_subtype(name));
        assert_eq!(o.card.info().deck_limit, None);
        assert_colors(&mut g, id, &[i]);
    }
    for (name, options) in [("Wind-Scarred Crag", [0, 3]), ("Thornwood Falls", [1, 4])] {
        let mut g = scenario(P0);
        let land = play(&mut g, name);
        assert!(g.object_view(land).tapped);
        settle(&mut g);
        assert_eq!(life(&g), [21, 20]);
        assert_colors(&mut g, land, &options);
    }
    for count in [2, 3] {
        let mut g = scenario(P0);
        for _ in 0..count {
            put(&mut g, P0, "Forest", Zone::Battlefield);
        }
        let passage = play(&mut g, "Fabled Passage");
        let invalid = put(&mut g, P0, "Witch's Cottage", Zone::Library);
        let basic = put(&mut g, P0, "Swamp", Zone::Library);
        act(&mut g, activate(passage, 0));
        if g.state.announcing.is_some() {
            pay(&mut g);
        }
        assert_eq!(g.object_view(passage).zone, Zone::Graveyard);
        pass_pair(&mut g);
        reject(&mut g, Action::ChooseSearch { card: invalid });
        branch(&mut g, Action::ChooseSearch { card: basic });
        if g.legal_actions().contains(&Action::FinishSearch) {
            act(&mut g, Action::FinishSearch);
        }
        settle(&mut g);
        assert_eq!(g.object_view(basic).zone, Zone::Battlefield);
        assert_eq!(g.object_view(basic).tapped, count == 2);
    }
}

const CASTLES: [(&str, &str); 5] = [
    ("Castle Ardenvale", "Plains"),
    ("Castle Vantress", "Island"),
    ("Castle Locthwain", "Swamp"),
    ("Castle Embereth", "Mountain"),
    ("Castle Garenbrig", "Forest"),
];

#[test]
fn each_castle_requires_its_controllers_corresponding_basic_land_type() {
    for (color, (name, kind)) in CASTLES.into_iter().enumerate() {
        for control in [false, true] {
            let mut g = scenario(P0);
            put(&mut g, P1, kind, Zone::Battlefield);
            put(&mut g, P0, CASTLES[(color + 1) % 5].1, Zone::Battlefield);
            if control {
                let typed = [
                    "Idyllic Grange",
                    "Mystic Sanctuary",
                    "Witch's Cottage",
                    "Dwarven Mine",
                    "Gingerbread Cabin",
                ][color];
                let id = put(&mut g, P0, typed, Zone::Battlefield);
                g.state.objects[id as usize].tapped = true;
            }
            let id = play(&mut g, name);
            assert_eq!(g.object_view(id).tapped, !control, "{name}");
            assert_colors(&mut g, id, &[color]);
        }
    }
}
fn castle(g: &mut Game, name: &str, payment: Mana) {
    let id = put(g, P0, name, Zone::Battlefield);
    g.state.players[0].mana = payment;
    branch(g, activate(id, 1));
    reject(g, Action::PayCosts { payment: [0; 6] });
    act(g, Action::PayCosts { payment });
    assert!(g.object_view(id).tapped);
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn ardenvale_makes_a_white_human_and_embereth_boosts_only_the_present_team() {
    let mut g = scenario(P0);
    let enemy = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    castle(&mut g, "Castle Ardenvale", [2, 0, 0, 0, 0, 2]);
    settle(&mut g);
    let team = tokens(&g, P0);
    assert_eq!(team.len(), 1);
    let human = &team[0];
    assert!(human.has_subtype("Human") && human.is_creature());
    assert_eq!((human.colors, human.power, human.toughness), (1, 1, 1));
    castle(&mut g, "Castle Embereth", [0, 0, 0, 2, 0, 1]);
    settle(&mut g);
    let late = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&g, human.id), (2, 1));
    assert_eq!(stats(&g, enemy), (2, 2));
    assert_eq!(stats(&g, late), (2, 2));
    g.state.step = Step::End;
    pass_pair(&mut g);
    assert_eq!(stats(&g, human.id), (1, 1));
}

#[test]
fn locthwain_draws_before_measuring_hand_size_and_vantress_scries_two_privately() {
    let mut g = scenario(P0);
    put(&mut g, P0, "Jousting Dummy", Zone::Hand);
    let top = put(&mut g, P0, "Gingerbrute", Zone::Library);
    let bottom = put(&mut g, P0, "Fabled Passage", Zone::Library);
    castle(&mut g, "Castle Vantress", [0, 2, 0, 0, 0, 2]);
    pass_pair(&mut g);
    assert!(g.observe(P1).library_choice.is_none());
    assert_eq!(g.observe(P0).library_choice.unwrap().remaining.len(), 2);
    for (card, destination) in [
        (bottom, LibraryDestination::Bottom),
        (top, LibraryDestination::Top),
    ] {
        branch(&mut g, Action::ArrangeLibrary { card, destination });
    }
    settle(&mut g);
    assert_eq!(g.state.players[0].library.first(), Some(&bottom));
    assert_eq!(g.top_library_card(P0), Some(top));
    castle(&mut g, "Castle Locthwain", [0, 0, 2, 0, 0, 1]);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    assert_eq!(g.hand_count(P0), 2);
    assert_eq!(life(&g), [18, 20]);
}

#[test]
fn garenbrig_funds_creatures_and_their_battlefield_abilities_only() {
    let mut g = scenario(P0);
    let id = put(&mut g, P0, "Castle Garenbrig", Zone::Battlefield);
    let dummy = put(&mut g, P0, "Jousting Dummy", Zone::Battlefield);
    let egg = put(&mut g, P0, "Golden Egg", Zone::Battlefield);
    let artifact = put(&mut g, P0, "Lucky Clover", Zone::Hand);
    let monster = put(&mut g, P0, "Prophet of the Peak", Zone::Hand);
    let mana = [0, 0, 0, 0, 2, 2];
    g.state.players[0].mana = mana;
    assert!(
        g.legal_actions()
            .contains(&Action::AnnounceCast { card: monster })
    );
    let six = [0, 0, 0, 0, 6, 0];
    branch(
        &mut g,
        Action::ActivateMana {
            card: id,
            ability: 1,
            payment: mana,
            counter_payment: Counters::default(),
            production: six,
        },
    );
    assert!(g.object_view(id).tapped);
    assert_eq!(g.state.players[0].mana, six);
    assert!(g.state.stack.is_empty());
    reject(&mut g, Action::AnnounceCast { card: artifact });
    reject(&mut g, activate(egg, 1));
    // A cycling ability of a card in hand has no creature permanent as its source.
    let rex = put(&mut g, P0, "Titanoth Rex", Zone::Hand);
    reject(&mut g, activate(rex, 0));
    let mut adamant = g.clone();
    for remaining in [3, 0] {
        let walker = put(&mut adamant, P0, "Henge Walker", Zone::Hand);
        cast_exact(&mut adamant, walker, None, [0, 0, 0, 0, 3, 0]);
        settle(&mut adamant);
        assert_eq!(adamant.counter_count(walker, CounterKind::PlusOne), 1);
        assert_eq!(adamant.state.players[0].mana, [0, 0, 0, 0, remaining, 0]);
    }
    let mut ordinary = g.clone();
    ordinary.state.players[0].mana[5] = 2;
    cast_exact(&mut ordinary, artifact, None, [0, 0, 0, 0, 0, 2]);
    assert_eq!(ordinary.state.players[0].mana, six);
    let mut child = g.clone();
    act(&mut child, activate(dummy, 0));
    pay(&mut child);
    settle(&mut child);
    assert_eq!(stats(&child, dummy), (3, 1));
    cast_exact(&mut g, monster, None, six);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    pass_pair(&mut g);
    assert_eq!(stats(&g, monster), (5, 5));
}

#[test]
fn tournament_grounds_restricts_only_colored_mana_and_checks_the_cast_face() {
    let mut g = scenario(P0);
    let id = play(&mut g, "Tournament Grounds");
    assert_colors(&mut g, id, &[0, 2, 3, 5]);
    let knight = put(&mut g, P0, "Foulmire Knight", Zone::Hand);
    let armor = put(&mut g, P0, "Shining Armor", Zone::Hand);
    let slipper = put(&mut g, P0, "Crystal Slipper", Zone::Battlefield);
    let puppet = put(&mut g, P0, "Inquisitive Puppet", Zone::Hand);
    put(&mut g, P0, "Gingerbrute", Zone::Battlefield);
    let tap = |ability, production| Action::ActivateMana {
        card: id,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    };
    let mut any = g.clone();
    branch(&mut any, tap(0, [0, 0, 0, 0, 0, 1]));
    cast(&mut any, puppet, None);
    let white = [1, 0, 0, 0, 0, 0];
    let mut equipment = g.clone();
    equipment.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    branch(&mut equipment, tap(1, white));
    cast_exact(&mut equipment, armor, None, [1, 0, 0, 0, 0, 1]);
    let black = [0, 0, 1, 0, 0, 0];
    branch(&mut g, tap(1, black));
    reject(&mut g, activate(slipper, 0));
    reject(&mut g, Action::AnnounceCast { card: puppet });
    let mut inset = g.clone();
    inset.state.players[0].mana[5] = 2;
    reject(&mut inset, Action::AnnounceAdventure { card: knight });
    cast_exact(&mut g, knight, None, black);
    settle(&mut g);
    assert!(g.on_battlefield(knight));
}

fn with_basics(name: &str, n: usize) -> Game {
    let mut g = scenario(P0);
    put(&mut g, P1, name, Zone::Battlefield);
    for _ in 0..n {
        put(&mut g, P0, name, Zone::Battlefield);
    }
    g
}

#[test]
fn a_fourth_typed_land_must_enter_untapped_to_create_a_dwarf_or_food() {
    for (land, kind, color, token) in [
        ("Dwarven Mine", "Mountain", 3, "Dwarf"),
        ("Gingerbread Cabin", "Forest", 4, "Food"),
    ] {
        for n in [2, 3] {
            let mut g = with_basics(kind, n);
            let id = play(&mut g, land);
            let o = g.object_view(id);
            assert!(o.has_subtype(kind) && !o.card.is_basic_land());
            assert_eq!(o.tapped, n == 2);
            assert_eq!(g.state.stack.len(), usize::from(n == 3));
            settle(&mut g);
            assert_colors(&mut g, id, &[color]);
            let made = tokens(&g, P0);
            assert_eq!(made.len(), usize::from(n == 3));
            if let Some(o) = made.first() {
                assert!(o.has_subtype(token));
                if token == "Dwarf" {
                    assert_eq!((o.power, o.toughness, o.colors), (1, 1, 8));
                } else {
                    assert!(!o.is_creature() && o.card.is_artifact());
                }
            }
        }
    }
}

#[test]
fn idyllic_grange_requires_an_own_creature_and_puts_one_counter_on_it() {
    for n in [2, 3] {
        let mut g = with_basics("Plains", n);
        let ours = put(&mut g, P0, "Gingerbrute", Zone::Battlefield);
        let theirs = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
        let land = play(&mut g, "Idyllic Grange");
        assert_eq!(g.object_view(land).tapped, n == 2);
        if n == 3 {
            reject(&mut g, target(theirs));
            reject(&mut g, target(land));
            aim(&mut g, Target::Card(ours));
        }
        settle(&mut g);
        assert_eq!(g.object_view(ours).counters.plus_one, u64::from(n == 3));
        assert_colors(&mut g, land, &[0]);
    }
}

#[test]
fn sanctuary_and_cottage_use_optional_own_graveyard_targets_and_recheck_incarnation() {
    for (name, kind, color, allowed, wrong) in [
        ("Witch's Cottage", "Swamp", 2, "Gingerbrute", "Opt"),
        ("Mystic Sanctuary", "Island", 1, "Opt", "Gingerbrute"),
        ("Mystic Sanctuary", "Island", 1, "Reave Soul", "Gingerbrute"),
    ] {
        for n in [2, 3] {
            let mut g = with_basics(kind, n);
            let ok = put(&mut g, P0, allowed, Zone::Graveyard);
            let no = put(&mut g, P0, wrong, Zone::Graveyard);
            let theirs = put(&mut g, P1, allowed, Zone::Graveyard);
            let id = play(&mut g, name);
            assert_eq!(g.object_view(id).tapped, n == 2);
            if n == 2 {
                assert!(g.state.stack.is_empty());
                assert_colors(&mut g, id, &[color]);
                continue;
            }
            reject(&mut g, target(no));
            reject(&mut g, target(theirs));
            aim(&mut g, Target::Card(ok));
            let mut stale = g.clone();
            stale.move_object(ok, Zone::Hand);
            stale.move_object(ok, Zone::Graveyard);
            settle(&mut stale);
            assert_eq!(stale.object_view(ok).zone, Zone::Graveyard);
            pass_pair(&mut g);
            for accept in [false, true] {
                let mut child = g.clone();
                branch(&mut child, Action::ChooseOptional { accept });
                settle(&mut child);
                assert_eq!(child.top_library_card(P0) == Some(ok), accept);
                assert_eq!(
                    child.object_view(ok).zone,
                    if accept {
                        Zone::Library
                    } else {
                        Zone::Graveyard
                    }
                );
                assert_colors(&mut child, id, &[color]);
            }
        }
    }
}

#[test]
fn the_lands_bonus_uses_the_result_of_ordered_tap_replacements() {
    let mut g = scenario(P0);
    let enchantment = put(&mut g, P0, "Spelunking", Zone::Battlefield);
    let cabin = put(&mut g, P0, "Gingerbread Cabin", Zone::Hand);
    let intrinsic = g.object_ref(cabin);
    let external = g.object_ref(enchantment);
    branch(&mut g, Action::PlayLand { card: cabin });
    assert!(matches!(g.state.pending, Pending::EntryReplacement { .. }));
    for (source, first_tapped) in [(intrinsic, true), (external, false)] {
        let mut child = g.clone();
        branch(
            &mut child,
            Action::ChooseEntryReplacement {
                source,
                intrinsic: first_tapped,
            },
        );
        assert_eq!(child.object_view(cabin).tapped, !first_tapped);
        // A later tap cannot undo the trigger. Untapping an entered land cannot create one.
        child.state.objects[cabin as usize].tapped = first_tapped;
        child.prepare_triggers();
        settle(&mut child);
        let food = tokens(&child, P0);
        assert_eq!(food.len(), usize::from(first_tapped));
        assert!(food.iter().all(|o| o.has_subtype("Food")));
    }
}

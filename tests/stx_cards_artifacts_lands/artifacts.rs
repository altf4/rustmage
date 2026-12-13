use super::*;

#[test]
fn a_codex_mana_activation_funds_a_pending_spell_and_exiles_only_the_first_strictly_cheaper_spell_for_free()
 {
    let p = Player::P1;
    let mut g = scenario(p);
    let codie = put(&mut g, p, "Codie, Vociferous Codex", Zone::Battlefield);
    let permanent = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: permanent });
    let land = put(&mut g, p, "Island", Zone::Hand);
    checked(&mut g, Action::PlayLand { card: land });
    let hit = put(&mut g, p, "Shock", Zone::Library);
    let equal = put(&mut g, p, "Divination", Zone::Library);
    let skipped = put(&mut g, p, "Hill Giant", Zone::Library);
    let old = put(&mut g, p, "Forest", Zone::Library);
    let original = put(&mut g, p, "Divination", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
    act(&mut g, Action::AnnounceCast { card: original });
    let mana_action = Action::ActivateMana {
        card: codie,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0, 0, 0, 0, 0, 4],
        production: [1, 1, 1, 1, 1, 0],
    };
    checked(&mut g, mana_action);
    assert_eq!(g.state.players[p.index()].mana, [1, 1, 1, 1, 1, 0]);
    assert!(g.state.stack.is_empty());
    pay(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    let mut lost = g.clone();
    act(&mut lost, Action::Pass);
    let negate = put(&mut lost, p.other(), "Negate", Zone::Hand);
    cast(&mut lost, negate, Some(Target::Spell(original)));
    finish(&mut lost);
    assert_eq!(lost.object_view(hit).zone, Zone::Exile);
    assert_eq!(lost.state.players[p.index()].cards_drawn_this_turn, 0);
    pass_pair(&mut g);
    assert!(
        g.state.players[p.index()].library[..3]
            .iter()
            .all(|id| [equal, skipped, old].contains(id))
    );
    assert_eq!(g.object_view(hit).zone, Zone::Exile);
    assert!(g.observe(p.other()).objects.iter().any(|o| o.id == hit));
    finish(&mut g);
    let action = Action::AnnounceExileFree {
        card: hit,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    let mut expired = g.clone();
    next_main(&mut expired);
    assert!(!expired.has_exile_free_permission(p, hit));
    g.state.players[p.index()].mana = [0; 6];
    checked(&mut g, action);
    target(&mut g, Target::Player(p.other()));
    pay(&mut g);
    finish(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    assert_eq!(g.object_view(hit).zone, Zone::Graveyard);
}

#[test]
fn the_archivist_puts_a_card_on_its_owners_library_bottom_and_the_wall_mills_only_its_controller() {
    let p = Player::P0;
    let mut root = scenario(p);
    let archivist = put(&mut root, p, "Cogwork Archivist", Zone::Battlefield);
    let wall = put(&mut root, p, "Excavated Wall", Zone::Battlefield);
    let own = put(&mut root, p, "Shock", Zone::Graveyard);
    let enemy = put(&mut root, p.other(), "Island", Zone::Graveyard);
    for (id, owner) in [(own, p), (enemy, p.other())] {
        let mut g = root.clone();
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
        activate(&mut g, archivist, 0, Some(Target::Card(id)));
        finish(&mut g);
        assert!(g.object_view(archivist).tapped);
        assert_eq!(g.state.players[owner.index()].library[0], id);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    }
    let mut block = root.clone();
    next_main(&mut block);
    let dragon = put(&mut block, p.other(), "Shivan Dragon", Zone::Battlefield);
    attack(&mut block, &[dragon]);
    reach(&mut block, |g| {
        g.legal_actions().contains(&Action::FinishBlockers)
    });
    reject(
        &mut block,
        Action::Block {
            attacker: dragon,
            blocker: wall,
        },
    );
    checked(
        &mut block,
        Action::Block {
            attacker: dragon,
            blocker: archivist,
        },
    );
    let mut atk = root.clone();
    reach(&mut atk, |g| g.state.pending == Pending::Attackers);
    reject(&mut atk, Action::Attack { card: wall });
    let top = put(&mut root, p, "Grizzly Bears", Zone::Library);
    let other_lib = root.state.players[p.other().index()].library.clone();
    root.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    activate(&mut root, wall, 0, None);
    finish(&mut root);
    assert!(root.object_view(wall).tapped);
    assert_eq!(root.object_view(top).zone, Zone::Graveyard);
    assert_eq!(root.state.players[p.other().index()].library, other_lib);
}

#[test]
fn the_letter_makes_each_color_immediately_or_sacrifices_before_a_respondable_draw() {
    let p = Player::P1;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Letter of Acceptance", Zone::Battlefield);
    let top = put(&mut g, p, "Murder", Zone::Library);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    for color in 0..5 {
        let mut b = g.clone();
        checked(&mut b, mana(id, 0, color, [0; 6]));
        assert_eq!(b.state.players[p.index()].mana[color], 1);
        assert!(b.state.stack.is_empty());
        reject(&mut b, ability(id, 1));
    }
    reject(&mut g, mana(id, 0, 5, [0; 6]));
    activate(&mut g, id, 1, None);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    assert_eq!(g.object_view(top).zone, Zone::Library);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    finish(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
}

#[test]
fn a_golem_copies_its_controllers_sole_targeted_spell_for_two_and_the_copy_can_choose_a_new_creature()
 {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Reflective Golem", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let mut foreign = g.clone();
    let spell = put(&mut foreign, p.other(), "Giant Growth", Zone::Hand);
    act(&mut foreign, Action::Pass);
    cast(&mut foreign, spell, Some(Target::Card(source)));
    finish(&mut foreign);
    assert_eq!(stats(&foreign, source), (5, 6));
    let mut split = g.clone();
    let spell = put(&mut split, p, "Hunter's Mark", Zone::Hand);
    crate::support::announce(
        &mut split,
        spell,
        &[Target::Card(source), Target::Card(other)],
    );
    finish(&mut split);
    assert_eq!(stats(&split, source), (3, 4));
    let grow = put(&mut g, p, "Giant Growth", Zone::Hand);
    cast(&mut g, grow, Some(Target::Card(source)));
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    let mut removed = g.clone();
    act(&mut removed, Action::Pass);
    let counter = put(&mut removed, p.other(), "Negate", Zone::Hand);
    cast(&mut removed, counter, Some(Target::Spell(grow)));
    reach(&mut removed, |g| {
        g.legal_actions().contains(&Action::DeclineResolutionMana)
    });
    checked(
        &mut removed,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    checked(&mut removed, Action::FinishStackTargets);
    finish(&mut removed);
    assert_eq!(stats(&removed, source), (5, 6));
    reach(&mut g, |g| {
        g.legal_actions().contains(&Action::DeclineResolutionMana)
    });
    let mut no = g.clone();
    checked(&mut no, Action::DeclineResolutionMana);
    finish(&mut no);
    assert_eq!(stats(&no, source), (5, 6));
    checked(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    act(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(other),
        },
    );
    checked(&mut g, Action::FinishStackTargets);
    finish(&mut g);
    assert_eq!(stats(&g, source), (5, 6));
    assert_eq!(stats(&g, other), (6, 6));
}

#[test]
fn spells_and_committed_copies_add_books_and_both_expenditures_remove_their_counters_up_front() {
    let p = Player::P0;
    let mut g = scenario(p);
    let satchel = put(&mut g, p, "Spell Satchel", Zone::Battlefield);
    let spend_one_book = || Action::ActivateMana {
        card: satchel,
        ability: 0,
        counter_payment: Counters::of(CounterKind::Book, 1),
        production: [0, 0, 0, 0, 0, 1],
        payment: [0; 6],
    };
    let spend_three_books = || Action::AnnounceActivate {
        card: satchel,
        ability: 1,
        counter_payment: Counters::of(CounterKind::Book, 3),
    };
    reject(&mut g, spend_one_book());
    let teach = put(&mut g, p, "Teach by Example", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: teach });
    if matches!(g.state.pending, Pending::SpellCost { .. }) {
        choose(&mut g, |a| matches!(a, Action::ChooseSpellCost { .. }));
    }
    pay(&mut g);
    finish(&mut g);
    assert_eq!(g.counter_count(satchel, CounterKind::Book), 1);
    let mut one = g.clone();
    let before = one.state.players[p.index()].mana[5];
    reject(&mut one, mana(satchel, 0, 5, [0; 6]));
    checked(&mut one, spend_one_book());
    assert_eq!(one.state.players[p.index()].mana[5], before + 1);
    assert_eq!(one.counter_count(satchel, CounterKind::Book), 0);
    assert!(one.object_view(satchel).tapped);
    assert!(one.state.stack.is_empty());
    reject(&mut g, spend_three_books());
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Player(p.other())));
    reach(&mut g, |g| {
        g.legal_actions().contains(&Action::FinishStackTargets)
    });
    checked(&mut g, Action::FinishStackTargets);
    finish(&mut g);
    assert_eq!(g.counter_count(satchel, CounterKind::Book), 3);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, spend_three_books());
    g.state.players[p.index()].mana[5] = 3;
    reject(&mut g, ability(satchel, 1));
    checked(&mut g, spend_three_books());
    checked(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert!(g.object_view(satchel).tapped);
    assert_eq!(g.counter_count(satchel, CounterKind::Book), 0);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
}

#[test]
fn only_the_stadiums_offensive_combat_trigger_tests_ten_and_each_qualifying_creature_counts() {
    let p = Player::P0;
    let q = p.other();
    for own in [true, false] {
        let active = if own { p } else { q };
        let mut g = scenario(active);
        let stadium = put(&mut g, p, "Strixhaven Stadium", Zone::Battlefield);
        g.add_counter(stadium, CounterKind::Point, if own { 9 } else { 4 });
        let creatures =
            ["Grizzly Bears", "Hill Giant"].map(|n| put(&mut g, active, n, Zone::Battlefield));
        if own {
            let before = g.state.players[p.index()].mana[5];
            checked(&mut g, mana(stadium, 0, 5, [0; 6]));
            assert_eq!(g.state.players[p.index()].mana[5], before + 1);
            assert_eq!(g.counter_count(stadium, CounterKind::Point), 10);
            assert!(g.outcome().is_none());
        }
        attack(&mut g, &creatures);
        reach(&mut g, |g| {
            g.state.step == Step::CombatDamage
                && g.state.pending == Pending::Priority
                && g.state.stack.len() == 2
        });
        pass_pair(&mut g);
        if own {
            assert_eq!(g.outcome(), Some(Outcome::Winner(p)));
            assert_eq!(g.counter_count(stadium, CounterKind::Point), 0);
        } else {
            assert_eq!(g.counter_count(stadium, CounterKind::Point), 3);
            finish(&mut g);
            assert_eq!(g.counter_count(stadium, CounterKind::Point), 2);
            assert!(g.outcome().is_none());
        }
    }
}

#[test]
fn the_pennant_has_two_equip_prices_and_the_three_characteristics_follow_the_current_bearer() {
    let p = Player::P1;
    let mut g = scenario(p);
    let eq = put(&mut g, p, "Team Pennant", Zone::Battlefield);
    let own = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Pest Summoning", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    if matches!(g.state.pending, Pending::SpellCost { .. }) {
        choose(&mut g, |a| matches!(a, Action::ChooseSpellCost { .. }));
    }
    pay(&mut g);
    finish(&mut g);
    let token = g
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.zone == Zone::Battlefield && o.is_token())
        .unwrap()
        .id;
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, ability(eq, 1));
    act(&mut g, ability(eq, 0));
    for id in [own, other] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    target(&mut g, Target::Card(token));
    pay(&mut g);
    finish(&mut g);
    assert_eq!(stats(&g, token), (2, 2));
    assert!(
        g.keywords(token)
            .contains(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    );
    g.state.players[p.index()].mana[5] = 3;
    let mut combat = g.clone();
    reach(&mut combat, |g| {
        g.state.step == Step::BeginCombat && g.state.pending == Pending::Priority
    });
    reject(&mut combat, ability(eq, 0));
    reject(&mut combat, ability(eq, 1));
    act(&mut g, ability(eq, 1));
    assert!(g.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(token)
    }));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    target(&mut g, Target::Card(own));
    pay(&mut g);
    finish(&mut g);
    assert_eq!(stats(&g, token), (1, 1));
    assert!(!g.keywords(token).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&g, own), (4, 4));
    assert!(
        g.keywords(own)
            .contains(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    );
}

#[test]
fn boots_loot_for_the_equipment_controller_even_when_the_attacking_bearer_is_stolen() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let eq = put(&mut g, p, "Zephyr Boots", Zone::Battlefield);
    let bearer = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, p, "Island", Zone::Hand);
    let top = put(&mut g, p, "Divination", Zone::Library);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    activate(&mut g, eq, 0, Some(Target::Card(bearer)));
    finish(&mut g);
    assert!(g.keywords(bearer).contains(Keywords::FLYING));
    g.change_controller(g.object_ref(bearer), q);
    next_main(&mut g);
    attack(&mut g, &[bearer]);
    reach(&mut g, |g| {
        g.state.step == Step::CombatDamage
            && g.state.pending == Pending::Priority
            && !g.state.stack.is_empty()
    });
    let removal = put(&mut g, q, "Disenchant", Zone::Hand);
    g.state.players[q.index()].mana = [2; 6];
    cast(&mut g, removal, Some(Target::Card(eq)));
    reach(&mut g, |g| {
        g.legal_actions().contains(&Action::Discard { card: land })
    });
    assert_eq!(g.object_view(eq).zone, Zone::Graveyard);
    assert_eq!(g.actor(), Some(p));
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    assert!(g.observe(q).objects.iter().all(|o| o.id != top));
    checked(&mut g, Action::Discard { card: land });
    finish(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
}

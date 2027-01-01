//! Payment bounds and real interaction after spending or reserving a land.
use crate::support::*;
use rustmage::{AutoTapOptions, AutoTapStatus};
use rustmage_core::engine::funding::{
    FundingGoal, FundingState, planner::TEST_PAYMENT_PROJECTIONS,
};
use rustmage_core::engine::*;

pub(super) fn rhythm_funding(g: &Game, card: CardId, x: u32) -> (FundingState<'_>, FundingGoal) {
    let actor = g.actor().unwrap();
    let definition = g.state.objects[card as usize].card;
    let goal = FundingGoal {
        actor,
        required: definition.cost().0,
        generic: x,
        reserve: None,
        source: None,
    };
    let mut world = FundingState::from_game(g, &goal);
    world.set_purpose(g.spell_mana_purpose_for_card(actor, card, definition));
    (world, goal)
}

#[test]
fn state_slices_cannot_bypass_the_shared_work_limit() {
    fn count<T>(slice: &[T]) -> usize {
        slice.len()
    }
    let mut g = scenario(Player::P0);
    for _ in 0..48 {
        put(&mut g, Player::P0, "Death Baron", Zone::Battlefield);
    }
    let sources = &g.state.static_sources;
    let objects = &g.state.objects;
    let n = sources.len();
    let m = objects.len();
    let library = &g.state.players[0].library;
    let k = library.len();
    assert!(m >= n && n >= 48);
    // A range lends only the selected rows. Coercion to a slice lends
    // the whole table, including when it has shared storage.
    let twice = |rows, read: &dyn Fn() -> usize| {
        Game::limit_next_legality_check(rows + 2);
        g.check_work(|| read() + read())
    };
    assert_eq!(
        [
            twice(n, &|| count(&sources[..])),
            twice(m, &|| objects.iter().count()),
            twice(k, &|| count(&library[..])),
            twice(k, &|| count(library)),
            twice(n - 5, &|| count(&sources[5..])),
            twice(k - 5, &|| count(&library[5..])),
        ],
        [None; 6]
    );

    // A point lookup or two-element slice must stay constant time.
    Game::limit_next_legality_check(6);
    assert_eq!(
        g.check_work(|| {
            let id = sources[0];
            let _ = &objects[id as usize];
            count(&library[..2]) + count(&sources[..2])
        }),
        Some(4)
    );
}

#[test]
fn payment_projection_reads_only_the_index_and_the_required_object() {
    let p = Player::P0;
    let mut g = scenario(p);
    for _ in 0..48 {
        put(&mut g, p, "Forest", Zone::Battlefield);
    }
    let land = put(&mut g, p, "Mountain", Zone::Battlefield);
    let spell = put(&mut g, p, "Nature's Rhythm", Zone::Hand);
    let (mut world, _) = rhythm_funding(&g, spell, 2);
    let index = world.resource_by_id[land as usize];
    world.resources[index].object.tapped = true;
    assert!(!g.state.objects[land as usize].tapped);
    for id in [land, spell] {
        let read = || ability_world::CharacteristicWorld::object(&world, id).tapped;
        Game::limit_next_legality_check(1);
        assert_eq!(g.check_work(read), None);
        Game::limit_next_legality_check(2);
        assert_eq!(g.check_work(read), Some(id == land), "card {id}");
    }
    Game::limit_next_legality_check(1);
    assert_eq!(
        g.check_work(|| world.resources.get_mut(index).unwrap().id),
        Some(land)
    );
}

#[test]
fn a_private_view_reads_each_hidden_zone_once_and_keeps_both_counts() {
    let p = Player::P0;
    let mut g = scenario(p);
    for _ in 0..128 {
        put(&mut g, p, "Forest", Zone::Library);
        put(&mut g, p, "Mountain", Zone::Hand);
    }
    let card = put(&mut g, p, "Island", Zone::Hand);
    let before = g.snapshot();
    let n = g.state.objects.len();
    // One pass over object rows and each library's ordered card IDs.
    Game::limit_next_legality_check(n + 144 + 64);
    let view = g
        .check_work(|| g.observe(p.other()))
        .expect("hidden rows read only once");
    assert!(view.objects.is_empty());
    assert_eq!(view.players[0].library_count, 136);
    assert_eq!(view.players[1].library_count, 8);
    assert_eq!(view.players[0].hand_count, 129);
    assert_eq!(view.players[1].hand_count, 0);
    let shown = g.object_ref(card);
    g.state.known_hand.push(shown);
    assert_eq!(
        g.observe(p.other())
            .objects
            .iter()
            .map(|o| o.reference)
            .collect::<Vec<_>>(),
        [shown]
    );
    // A private draw after a shuffle must not inherit the old reveal.
    g.move_object(card, Zone::Library);
    g.shuffle_library_cards(p);
    g.move_object(card, Zone::Hand);
    assert_ne!(shown, g.object_ref(card));
    assert!(g.state.known_hand.is_empty());
    g.state.known_hand.push(shown);
    assert!(g.observe(p.other()).objects.is_empty());
    g.restore(&before).unwrap();
    assert_eq!(g.observe(p).objects.len(), 129);
}
#[test]
fn empty_type_effect_tables_skip_the_land_timeline() {
    use rustmage_core::cards::{
        AnimationCreatureTypes, AnimationDuration, AnimationSpec, Keywords,
    };
    let p = Player::P0;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    Game::limit_next_legality_check(0);
    assert_eq!(
        g.check_work(|| subtypes::basic_land_timeline(&g, id).has_events),
        Some(false)
    );
    let snap = g.snapshot();
    g.change_object_form(
        g.object_ref(id),
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((2, 2)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        characteristic_layers::AnimationTypeMode::AddCreatureAndLand,
    );
    assert!(subtypes::basic_land_timeline(&g, id).has_events);
    g.restore(&snap).unwrap();
    assert!(!subtypes::basic_land_timeline(&g, id).has_events);
}
#[test]
fn absent_copy_and_counter_tables_do_not_reread_the_source() {
    use rustmage_core::cards::CounterKind;
    use rustmage_core::engine::ability_world::CharacteristicWorld;

    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Forest", Zone::Battlefield);
    let spell = put(&mut g, p, "Nature's Rhythm", Zone::Hand);
    let before = g.snapshot();
    let (world, _) = rhythm_funding(&g, spell, 0);

    // Reading the generation buys nothing when the sparse tables are absent.
    Game::limit_next_legality_check(0);
    let empty = g.check_work(|| {
        g.stored_recipe(source).is_none()
            && world.stored_recipe(source).is_none()
            && !g.face_down(source)
            && !world.face_down(source)
    });
    Game::limit_next_legality_check(1);
    let native = g.check_work(|| g.counter_count(source, CounterKind::Oil));
    Game::limit_next_legality_check(2);
    let projected = g.check_work(|| world.counter_count(source, CounterKind::Oil));
    assert_eq!((empty, native, projected), (Some(true), Some(0), Some(0)));

    g.set_copy_recipe(
        g.object_ref(source),
        CopyRecipe::new(rustmage::Card::Forest),
    );
    g.add_counter(source, CounterKind::Oil, 2);
    let (changed, _) = rhythm_funding(&g, spell, 0);
    assert!(g.stored_recipe(source).is_some());
    assert!(changed.stored_recipe(source).is_some());
    assert_eq!(changed.counter_count(source, CounterKind::Oil), 2);
    g.restore(&before).unwrap();
    assert!(g.stored_recipe(source).is_none());
    assert_eq!(g.counter_count(source, CounterKind::Oil), 0);
}

#[test]
fn nested_legality_tables_reserve_one_pass_when_borrowed() {
    let p = Player::P0;
    let mut g = scenario(p);
    for _ in 0..48 {
        put(&mut g, p, "Death Baron", Zone::Battlefield);
    }
    let spell = put(&mut g, p, "Nature's Rhythm", Zone::Hand);
    let (mut projection, _) = rhythm_funding(&g, spell, 0);
    projection.prepare_entry_projection();
    let sources = &projection.entry_projection.as_ref().unwrap().static_sources;
    let n = sources.len();
    assert!(n >= 48);
    Game::limit_next_legality_check(n);
    assert_eq!(
        g.check_work(|| (0..n).filter(|&i| sources[i] != CardId::MAX).count()),
        Some(n)
    );
    Game::limit_next_legality_check(n + 2);
    assert_eq!(
        g.check_work(|| !sources.contains(&CardId::MAX) && !sources.contains(&CardId::MAX)),
        None
    );
}

#[test]
fn linear_lookup_batch_entry_keeps_source_order_without_repeated_scans() {
    let p = Player::P0;
    let mut g = scenario(p);
    for _ in 0..32 {
        put(&mut g, p, "Death Baron", Zone::Battlefield);
    }
    let mut expected = g.state.static_sources.to_vec();
    let mut ids = (0..32)
        .map(|_| put(&mut g, p, "Forest", Zone::Hand))
        .collect::<Vec<_>>();
    ids.reverse();
    let moves = ids
        .iter()
        .map(|&id| g.entry_move(id, Zone::Battlefield, false))
        .collect::<Vec<_>>();
    let spell = put(&mut g, p, "Nature's Rhythm", Zone::Hand);
    let (seed, _) = rhythm_funding(&g, spell, 0);
    expected.extend_from_slice(&ids);
    Game::take_relation_reads();
    assert!(seed.commit_projected_entries(moves, &[], &mut |result| {
        let projection = result.entry_projection.as_ref().unwrap();
        assert_eq!(projection.static_sources, expected);
        assert_eq!(
            projection
                .entered
                .iter()
                .map(|fact| fact.object.card)
                .collect::<Vec<_>>(),
            ids
        );
        true
    }));
    let reads = Game::take_relation_reads();
    assert!(
        reads <= 3 * expected.len(),
        "{reads} static source reads for {} records",
        expected.len()
    );
    assert!(seed.entry_projection.is_none());
}

#[test]
fn x_menu_round_trip() {
    let p = Player::P0;
    for copies in [0, 96] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        let card = put(&mut g, p, "Doppelgang", Zone::Hand);
        for _ in 0..8 {
            put(&mut g, p, "Island", Zone::Battlefield);
            put(&mut g, p, "Forest", Zone::Battlefield);
        }
        // Repeated static sources exhaust the work limit if each X probe
        // rebuilds the same ability information.
        for _ in 0..copies {
            put(&mut g, p.other(), "Doubling Season", Zone::Battlefield);
        }
        act(&mut g, Action::AnnounceCast { card });
        let view = g.observe(p);
        assert!(!view.manual_actions);
        for value in 0..=4 {
            let choice = Action::ChooseX { value };
            let index = view.actions.iter().position(|a| a == &choice).unwrap();
            let mut raw = g.clone();
            let mut indexed = g.clone();
            assert_eq!(
                (
                    raw.apply(p, choice),
                    indexed.apply_index(p, view.revision, index)
                ),
                (Ok(()), Ok(())),
                "X = {value} with {copies} static sources"
            );
            assert_eq!(raw.snapshot(), indexed.snapshot());
            assert_eq!(raw.revision(), indexed.revision());
        }

        let domain = view.x_choice.unwrap();
        assert_eq!(
            domain.intervals,
            [XInterval {
                minimum: 0,
                maximum: 4
            }]
        );
        assert!(domain.alternating.is_empty());
        assert_eq!(g.legal_action_space().x_choice.as_ref(), Some(&domain));
        assert!(g.observe(p.other()).x_choice.is_none());
        reject(&mut g, Action::ChooseX { value: 5 });

        // Nested queries must share the outer allowance, even on exhaustion.
        Game::limit_next_legality_check(0);
        assert_eq!(g.check_work(|| g.x_choice()), None);
        assert_eq!(g.x_choice(), Some(domain));
    }
}

#[test]
fn post_choice_cast_check_gets_one_shared_limit() {
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[0].mana = [0; 6];
    for _ in 0..16 {
        put(&mut g, p, "Forest", Zone::Battlefield);
    }
    let spell = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    let before = g.snapshot();
    assert_eq!(g.current_cast_costs_fundable(), Some(true));
    Game::limit_next_legality_check(1);
    assert_eq!(g.current_cast_costs_fundable(), Some(false));
    assert_eq!(g.current_cast_costs_fundable(), Some(true));
    assert_eq!(g.snapshot(), before);
}

#[test]
fn repeated_rule_table_scans_share_the_legal_query_budget() {
    let p = Player::P0;
    let mut g = scenario(p);
    for _ in 0..48 {
        put(&mut g, p, "Death Baron", Zone::Battlefield);
    }
    let sources = &g.state.static_sources;
    let n = sources.len();
    assert!(n >= 48);
    let missing = CardId::MAX;
    // Each way of borrowing the same table must debit the same root,
    // including a nested query and a slice read by another helper.
    Game::limit_next_legality_check(n + 2);
    assert_eq!(
        g.check_work(|| {
            assert!(!sources.contains(&missing));
            g.check_work(|| sources.iter().position(|&id| id == missing))
        }),
        None
    );
    Game::limit_next_legality_check(n + 2);
    assert_eq!(
        g.check_work(|| {
            let explicit: &[CardId] = sources;
            assert_eq!(explicit.len(), n);
            for &id in sources {
                assert_ne!(id, missing);
            }
        }),
        None
    );
    // An indexed pass must fit. No partial debit leaks into the next call.
    Game::limit_next_legality_check(n + 2);
    assert_eq!(
        g.check_work(|| (0..n).all(|i| sources[i] != missing)),
        Some(true)
    );
    assert_eq!(g.check_work(|| sources.contains(&missing)), Some(false));
}

#[test]
fn requiting_hex_blight_menu() {
    use rustmage_core::engine::funding::{
        cast_cost_planning::TEST_BLIGHT_SUBJECT_ROWS as ROWS, planner::units::TEST_UNIT_STEPS,
    };
    let p = Player::P0;
    let mixed = [
        "Blood Crypt",
        "Blood Crypt",
        "Gloomlake Verge",
        "Mountain",
        "Riverpyre Verge",
        "Riverpyre Verge",
        "Shipwreck Marsh",
        "Steam Vents",
        "Steam Vents",
        "Swamp",
    ];
    for (lands, has_creature) in [
        (vec!["Swamp"; 8], false),
        (vec!["Swamp"; 10], false),
        (vec!["Swamp"; 12], false),
        (vec!["Swamp"; 14], false),
        (vec!["Swamp"; 14], true),
        (mixed.to_vec(), false),
        (vec!["Swamp"; 128], false),
        (vec!["Swamp"; 512], false),
    ] {
        let mut g = scenario(p);
        for player in &mut g.state.players {
            player.mana = [0; 6];
        }
        g.state.turn = 22;
        let hex = put(&mut g, p, "Requiting Hex", Zone::Hand);
        for name in &lands {
            put(&mut g, p, name, Zone::Battlefield);
        }
        if has_creature {
            let id = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
            g.state.objects[id as usize].tapped = true;
        }
        put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
        act(&mut g, Action::AnnounceCast { card: hex });
        assert!(matches!(g.state.pending, Pending::BlightIntent { .. }));
        ROWS.set(0);
        TEST_UNIT_STEPS.set(0);
        TEST_PAYMENT_PROJECTIONS.set(0);
        let start = std::time::Instant::now();
        let v = g.observe(p);
        let n = lands.len();
        let rows = ROWS.get();
        let steps = TEST_UNIT_STEPS.get();
        let projections = TEST_PAYMENT_PROJECTIONS.get();
        eprintln!(
            "{n} lands, creature={has_creature}, {:?}, {rows} subject rows, {steps} mana rows, {projections} projections",
            start.elapsed()
        );
        assert!(!v.manual_actions);
        assert!(v.actions.contains(&Action::Concede));
        assert!(v.actions.contains(&Action::ChooseBlight { pay: false }));
        let pay = Action::ChooseBlight { pay: true };
        assert_eq!(v.actions.contains(&pay), has_creature);
        assert_eq!(v.actions.len(), if has_creature { 3 } else { 2 });
        assert!(
            // Each of the two decisions can inspect the whole input once,
            // including library and hand records in the funding world.
            rows > 0 && rows <= 2 * g.state.objects.len(),
            "{n} lands inspected {rows} subject rows"
        );
        assert!(steps <= 4 * (n + 3) && projections <= 4);
        if !has_creature {
            let before = g.snapshot();
            assert_eq!(g.apply(p, pay), Err(Error::IllegalAction));
            assert_eq!(before, g.snapshot());
        }
    }
}

#[test]
fn natures_rhythm_with_pollinator() {
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    g.state.players[p.index()].life = 8;
    g.state.turn = 15;
    let card = put(&mut g, p, "Nature's Rhythm", Zone::Hand);
    let [_, _, pollinator, _, _, _, _, swamp, _] = [
        "Blooming Marsh",
        "Forest",
        "Gene Pollinator",
        "Overgrown Tomb",
        "Starting Town",
        "Starting Town",
        "Stomping Ground",
        "Swamp",
        "Wastewood Verge",
    ]
    .map(|name| put(&mut g, p, name, Zone::Battlefield));
    for _ in 0..2 {
        spawn(&mut g, p, crate::treasure(), Zone::Battlefield);
    }
    // Every possible partner already makes one mana. X = 9 would need eleven.
    let (world, goal) = rhythm_funding(&g, card, 9);
    assert_eq!(world.total_mana_upper(), 10);
    assert!(!world.optimistic(&goal));

    let before = g.snapshot();
    TEST_PAYMENT_PROJECTIONS.set(0);
    let start = std::time::Instant::now();
    let view = g.observe(p);
    let expanded = TEST_PAYMENT_PROJECTIONS.get();
    eprintln!(
        "returned in {:?}, {} actions, {expanded} states expanded",
        start.elapsed(),
        view.actions.len()
    );
    // Two successful probes (X = 0 and 8) need 12 taps in all. Leave
    // room for a different search order without timing the test in CI.
    assert!(expanded <= 32, "expanded {expanded} funding states");
    assert_eq!(g.snapshot(), before);
    assert!(view.actions.contains(&Action::Pass));

    // A hidden replacement can put library cards in the funding inventory.
    // It cannot replace life there or let a hidden Safehouse borrow mana.
    let mut hidden = g.clone();
    for (seat, name) in [
        (p.other(), "Ashiok, Wicked Manipulator"),
        (p, "Mirran Safehouse"),
    ] {
        let top = hidden.top_library_card(seat).unwrap();
        hidden.state.objects[top as usize].card = rustmage::Card::from_name(name).unwrap();
        let (world, goal) = rhythm_funding(&hidden, card, 9);
        assert!(!world.optimistic(&goal), "hidden {name} disabled pruning");
        TEST_PAYMENT_PROJECTIONS.set(0);
        assert_eq!(hidden.observe(p).actions, view.actions);
        assert!(TEST_PAYMENT_PROJECTIONS.get() <= 32);
    }

    let manual = Action::AnnounceMana {
        card: pollinator,
        ability: 0,
        counter_payment: Default::default(),
        production: [0, 0, 0, 0, 1, 0],
    };
    let mut prepared = g.clone();
    act(&mut prepared, manual.clone());
    let object = prepared.object_ref(swamp);
    act(&mut prepared, Action::ChooseAdditionalCost { object });
    pay(&mut prepared);
    let cast = Action::AnnounceCast { card };
    let index = view.actions.iter().position(|a| *a == cast).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, view.revision, index).unwrap();
    act(&mut g, cast);
    assert_eq!(indexed.snapshot(), g.snapshot());
    let domain = g.observe(p).x_choice.unwrap();
    assert_eq!(
        domain.intervals,
        [XInterval {
            minimum: 0,
            maximum: 8
        }]
    );
    assert!(domain.alternating.is_empty());
    reject(&mut g, Action::ChooseX { value: 9 });
    act(&mut g, Action::ChooseX { value: 8 });

    reject(&mut g, manual);
    // The same high-X spell can be paid after the player converts the Swamp.
    let mut g = prepared;
    act(&mut g, Action::AnnounceCast { card });
    act(&mut g, Action::ChooseX { value: 8 });
    pay_with_exact_budget(&mut g, 10); // Seven lands, two Treasures, then pay.
    assert_eq!(g.object_view(card).zone, Zone::Stack);
    assert_eq!(g.state.stack.last().unwrap().x, Some(8));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
}

#[test]
fn pollinator_partners_only_count_their_independent_outputs() {
    let p = Player::P1;
    // A Forest and a Treasure cover the two green symbols. A potential
    // partner can contribute only an independently available ability.
    for (partner, tapped, maximum) in [
        ("Grizzly Bears", false, 0),
        ("Grizzly Bears", true, 0),
        ("Gene Pollinator", false, 0),
        ("Swamp", false, 1),
        ("Scene of the Crime", false, 1),
        ("Gilded Lotus", false, 3),
    ] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        let card = put(&mut g, p, "Nature's Rhythm", Zone::Hand);
        put(&mut g, p, "Forest", Zone::Battlefield);
        put(&mut g, p, "Gene Pollinator", Zone::Battlefield);
        spawn(&mut g, p, crate::treasure(), Zone::Battlefield);
        let other = put(&mut g, p, partner, Zone::Battlefield);
        g.state.objects[other as usize].tapped = tapped;
        let (world, goal) = rhythm_funding(&g, card, maximum);
        assert!(world.reachable(&goal));
        let (_, excess) = rhythm_funding(&g, card, maximum + 1);
        assert!(!world.reachable(&excess));
        act(&mut g, Action::AnnounceCast { card });
        assert_eq!(
            g.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 0,
                maximum,
            }],
            "{partner}, tapped={tapped}"
        );
    }
}

fn announce_rhythm(g: &mut Game, x: u32) {
    let p = g.actor().unwrap();
    g.state.players[p.index()].mana = [0; 6];
    let card = put(g, p, "Nature's Rhythm", Zone::Hand);
    let (world, goal) = rhythm_funding(g, card, x);
    assert!(world.optimistic(&goal), "pruned a legal X = {x} payment");
    act(g, Action::AnnounceCast { card });
    act(g, Action::ChooseX { value: x });
}

#[test]
fn pollinator_preserves_a_discounted_non_tap_mana_ability() {
    let p = Player::P0;
    let mut g = scenario(p);
    let forest = put(&mut g, p, "Forest", Zone::Battlefield);
    let tezzeret = put(&mut g, p, "Tezzeret, Betrayer of Flesh", Zone::Battlefield);
    let worker = put(&mut g, p, "Salvaged Manaworker", Zone::Battlefield);
    for id in [tezzeret, worker] {
        g.state.objects[id as usize].tapped = true;
    }
    // Even a discounted filter is an explicit action before the cast.
    let mut hidden = g.clone();
    put(
        &mut hidden,
        p.other(),
        "Ashiok, Wicked Manipulator",
        Zone::Library,
    );
    put(&mut hidden, p, "Mirran Safehouse", Zone::Library);
    put(&mut g, p, "Gene Pollinator", Zone::Battlefield);
    for mut g in [g, hidden] {
        g.state.players[p.index()].mana = [0; 6];
        let card = put(&mut g, p, "Nature's Rhythm", Zone::Hand);
        reject(&mut g, Action::AnnounceCast { card });
        act(
            &mut g,
            Action::ActivateMana {
                card: worker,
                ability: 0,
                payment: [0; 6],
                counter_payment: Default::default(),
                production: [0, 0, 0, 0, 1, 0],
            },
        );
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseX { value: 0 });
        act(&mut g, Action::TapMana { card: forest });
        pay(&mut g);
        assert_eq!(g.state.stack.last().unwrap().x, Some(0));
    }
}

#[test]
fn pollinator_preserves_doubled_tap_triggers() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Lwaxana Troi, Charming Guest", Zone::Battlefield);
    let cub = put(&mut g, p, "Badgermole Cub", Zone::Battlefield);
    g.state.objects[cub as usize].tapped = true;
    act(
        &mut g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Default::default(),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(cub),
        },
    );
    pay(&mut g);
    settle(&mut g);
    // Each Elf produces one green and triggers the Cub twice.
    let elves = [(); 2].map(|()| put(&mut g, p, "Llanowar Elves", Zone::Battlefield));
    put(&mut g, p, "Gene Pollinator", Zone::Battlefield);
    announce_rhythm(&mut g, 4);
    for card in elves {
        act(&mut g, Action::TapMana { card });
    }
    pay(&mut g);
    assert_eq!(g.state.stack.last().unwrap().x, Some(4));
}

#[test]
fn returned_pollinator_can_use_its_treasure_ability_without_a_partner() {
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let vraska = put(&mut g, p, "Vraska, the Silencer", Zone::Graveyard);
    let pollinator = put(&mut g, p.other(), "Gene Pollinator", Zone::Graveyard);
    let mut entry = g.entry_move(pollinator, Zone::Battlefield, true);
    entry.controller = p;
    entry.return_modification = Some((
        rustmage_core::cards::ReturnKind::Treasure,
        g.object_ref(vraska),
    ));
    g.stage_entries(vec![entry], None);
    g.advance_entries();
    g.state.objects[pollinator as usize].tapped = false;
    let card = put(&mut g, p, "Healer's Hawk", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    let grantor = g.object_ref(pollinator);
    act(
        &mut g,
        Action::TapGrantedMana {
            card: pollinator,
            grantor,
            production: [1, 0, 0, 0, 0, 0],
        },
    );
    pay(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Stack);
    assert_eq!(g.object_view(pollinator).zone, Zone::Graveyard);
}

fn pay_with_exact_budget(game: &mut Game, steps: usize) {
    let actor = game.actor().unwrap();
    let view = game.observe(actor);
    let id = view.attempt.unwrap().attempt_id;
    let start = view.revision;
    let options = AutoTapOptions::default();
    let before = game.snapshot();
    let plan = game.plan_mana_payment(actor, start, id, &options).unwrap();
    assert_eq!(plan.status, AutoTapStatus::Completed);
    assert_eq!(plan.actions.len(), steps);
    for limit in [0, 1, steps - 1] {
        assert_eq!(
            game.auto_pay_mana_with_limit(actor, start, id, &options, limit),
            Err(Error::StepLimitExceeded)
        );
        assert_eq!(game.revision(), start);
        assert_eq!(game.snapshot(), before);
        assert_eq!(
            serde_json::to_value(game.observe(actor)).unwrap(),
            serde_json::to_value(&view).unwrap()
        );
    }
    let mut manual = game.clone();
    for action in &plan.actions {
        act(&mut manual, action.clone());
    }
    let result = game
        .auto_pay_mana_with_limit(actor, start, id, &options, steps)
        .unwrap();
    assert_eq!(result, plan);
    assert_eq!(game.snapshot(), manual.snapshot());
    assert_eq!(game.revision(), start + steps as u64);
    assert_eq!(
        game.auto_pay_mana_with_limit(actor, start, id, &options, steps),
        Err(Error::StaleRevision)
    );
    assert_eq!(game.snapshot(), manual.snapshot());
}

#[test]
fn gigantosaurus_needs_five_taps_and_one_payment_or_commits_nothing() {
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let forests = [(); 5].map(|()| put(&mut game, p, "Forest", Zone::Battlefield));
    let card = put(&mut game, p, "Gigantosaurus", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card });
    pay_with_exact_budget(&mut game, 6);
    assert!(forests.into_iter().all(|id| game.object_view(id).tapped));
    assert_eq!(game.object_view(card).zone, Zone::Stack);
    settle(&mut game);
    assert_eq!(stats(&game, card), (10, 10));
}

fn targeted_cast(game: &mut Game, card: CardId, target: CardId) {
    act(game, Action::AnnounceCast { card });
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay_with_exact_budget(game, 2);
}

#[test]
fn holding_the_plains_lets_shardmages_rescue_answer_stab() {
    let p = Player::P0;
    let mut root = scenario(p);
    for seat in &mut root.state.players {
        seat.mana = [0; 6];
    }
    let first = put(&mut root, p, "Savannah Lions", Zone::Battlefield);
    let second = put(&mut root, p, "Savannah Lions", Zone::Hand);
    let rescue = put(&mut root, p, "Shardmage's Rescue", Zone::Hand);
    let plains = put(&mut root, p, "Plains", Zone::Battlefield);
    let stab = put(&mut root, p.other(), "Stab", Zone::Hand);
    put(&mut root, p.other(), "Swamp", Zone::Battlefield);
    for hold in [true, false] {
        let mut game = root.clone();
        if !hold {
            act(&mut game, Action::AnnounceCast { card: second });
            pay_with_exact_budget(&mut game, 2);
            settle(&mut game);
        }
        assert_eq!(game.object_view(plains).tapped, !hold);
        act(&mut game, Action::Pass);
        targeted_cast(&mut game, stab, first);
        act(&mut game, Action::Pass);
        if hold {
            targeted_cast(&mut game, rescue, first);
        } else {
            reject(&mut game, Action::AnnounceCast { card: rescue });
        }
        settle(&mut game);
        assert_eq!(game.object_view(stab).zone, Zone::Graveyard);
        assert_eq!(game.on_battlefield(first), hold);
        assert_eq!(game.on_battlefield(second), !hold);
        assert_eq!(game.on_battlefield(rescue), hold);
    }
}

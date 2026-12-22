use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const PLAYER: Player = Player::P0;
const RIVAL: Player = Player::P1;
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];

fn start(game: &mut Game, card: CardId, ability: u16, target: Option<CardId>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(card) = target {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn native(game: &mut Game, name: &str) -> CardId {
    let card = put(game, PLAYER, name, Zone::Hand);
    cast(game, card, None);
    card
}

fn mana(card: CardId, ability: u16, color: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        production: color,
        payment: [0; 6],
        counter_payment: Counters::default(),
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn optional(game: &mut Game, accept: bool) {
    act(game, Action::ChooseOptional { accept });
}

fn search(game: &mut Game, card: CardId) {
    act(game, Action::ChooseSearch { card });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(game, Action::FinishSearch);
    }
}

#[test]
fn one_artifacts_skullbombs_pay_their_sacrifice_and_only_draw_on_legal_resolution() {
    let cases = [
        ("Basilica Skullbomb", "Bear Cub", PLAYER, Zone::Battlefield),
        ("Dross Skullbomb", "Bear Cub", PLAYER, Zone::Graveyard),
        (
            "Furnace Skullbomb",
            "Prophetic Prism",
            PLAYER,
            Zone::Battlefield,
        ),
        ("Maze Skullbomb", "Bear Cub", PLAYER, Zone::Battlefield),
        ("Surgical Skullbomb", "Bear Cub", RIVAL, Zone::Battlefield),
    ];
    for (name, selected, owner, zone) in cases {
        let mut game = scenario(PLAYER);
        let bomb = put(&mut game, PLAYER, name, Zone::Battlefield);
        let target = put(&mut game, owner, selected, zone);
        let mut plain = game.clone();
        start(&mut plain, bomb, 0, None);
        assert_eq!(plain.object_view(bomb).zone, Zone::Graveyard, "{name}");
        settle(&mut plain);
        assert_eq!(plain.state.players[0].cards_drawn_this_turn, 1, "{name}");
        start(&mut game, bomb, 1, Some(target));
        let mut stale = game.clone();
        stale.move_object(target, Zone::Exile);
        settle(&mut stale);
        assert_eq!(stale.state.players[0].cards_drawn_this_turn, 0, "{name}");
        settle(&mut game);
        assert_eq!(game.state.players[0].cards_drawn_this_turn, 1, "{name}");
        assert_eq!(game.object_view(bomb).zone, Zone::Graveyard, "{name}");
        match name {
            "Basilica Skullbomb" => {
                assert_eq!(stats(&game, target), (4, 4));
                assert!(game.keywords(target).contains(Keywords::FLYING));
            }
            "Dross Skullbomb" | "Surgical Skullbomb" => {
                assert_eq!(game.object_view(target).zone, Zone::Hand)
            }
            "Furnace Skullbomb" => assert_eq!(game.counter_count(target, CounterKind::Oil), 2),
            "Maze Skullbomb" => {
                assert_eq!(stats(&game, target), (5, 5));
                assert!(game.keywords(target).contains(Keywords::TRAMPLE));
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn one_artifacts_searches_use_the_printed_qualifiers_and_destinations() {
    let mut mover = scenario(PLAYER);
    let land = put(&mut mover, PLAYER, "Island", Zone::Library);
    let myr = put(&mut mover, PLAYER, "Myr Convert", Zone::Library);
    let source = native(&mut mover, "Dune Mover");
    pass_pair(&mut mover);
    pass_pair(&mut mover);
    let unchanged = mover.state.players[0].library.clone();
    let mut decline = mover.clone();
    optional(&mut decline, false);
    assert_eq!(decline.state.players[0].library, unchanged);
    optional(&mut mover, true);
    reject(&mut mover, Action::ChooseSearch { card: myr });
    search(&mut mover, land);
    assert_eq!(mover.state.players[0].library.last(), Some(&land));
    assert_eq!(mover.object_view(source).toxic, 1);

    let mut smith = scenario(PLAYER);
    let myr = put(&mut smith, PLAYER, "Myr Convert", Zone::Library);
    let land = put(&mut smith, PLAYER, "Island", Zone::Library);
    native(&mut smith, "Myr Kinsmith");
    pass_pair(&mut smith);
    pass_pair(&mut smith);
    optional(&mut smith, true);
    reject(&mut smith, Action::ChooseSearch { card: land });
    search(&mut smith, myr);
    assert_eq!(smith.object_view(myr).zone, Zone::Hand);
}

#[test]
fn one_artifacts_myr_custodian_passes_a_private_scry_offer_to_the_opponent() {
    let mut game = scenario(PLAYER);
    native(&mut game, "Myr Custodian");
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(PLAYER).library_choice.unwrap().remaining.len(),
        2
    );
    assert!(game.observe(RIVAL).library_choice.is_none());
    for _ in 0..2 {
        choose(&mut game, |action| {
            matches!(
                action,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Top,
                    ..
                }
            )
        });
    }
    assert_eq!(game.actor(), Some(RIVAL));
    let mut decline = game.clone();
    optional(&mut decline, false);
    assert!(decline.observe(RIVAL).library_choice.is_none());
    optional(&mut game, true);
    assert!(game.observe(RIVAL).library_choice.is_some());
    assert!(game.observe(PLAYER).library_choice.is_none());
}

#[test]
fn one_artifacts_atlas_reads_corrupted_when_its_trigger_resolves() {
    let mut game = scenario(PLAYER);
    let atlas = put(&mut game, PLAYER, "Phyrexian Atlas", Zone::Battlefield);
    game.state.players[1].poison_counters = 2;
    act(&mut game, mana(atlas, 0, [1, 0, 0, 0, 0, 0]));
    assert_eq!(game.state.players[0].mana[0], 9);
    let mut unchanged = game.clone();
    settle(&mut unchanged);
    assert_eq!(unchanged.state.players[1].life, 20);
    game.state.players[1].poison_counters = 3;
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 19);
}

#[test]
fn one_artifacts_tablet_mana_and_draw_have_distinct_oil_thresholds() {
    let mut game = scenario(PLAYER);
    let tablet = put(
        &mut game,
        PLAYER,
        "Tablet of Compleation",
        Zone::Battlefield,
    );
    game.add_counter(tablet, CounterKind::Oil, 1);
    reject(&mut game, mana(tablet, 1, COLORLESS));
    start(&mut game, tablet, 0, None);
    settle(&mut game);
    assert_eq!(game.counter_count(tablet, CounterKind::Oil), 2);
    game.state.objects[tablet as usize].tapped = false;
    act(&mut game.clone(), mana(tablet, 1, COLORLESS));
    assert!(!game.legal_actions().iter().any(|action| matches!(action,
        Action::AnnounceActivate { card, ability: 2, .. } if *card == tablet
    )));
    game.add_counter(tablet, CounterKind::Oil, 3);
    start(&mut game, tablet, 2, None);
    settle(&mut game);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(game.counter_count(tablet, CounterKind::Oil), 5);
}

#[test]
fn one_artifacts_myr_convert_pays_life_and_tap_and_has_toxic() {
    let mut game = scenario(PLAYER);
    let myr = put(&mut game, PLAYER, "Myr Convert", Zone::Battlefield);
    let activate = mana(myr, 0, [0, 1, 0, 0, 0, 0]);
    let mut sick = game.clone();
    sick.state.objects[myr as usize].summoning_sick = true;
    reject(&mut sick, activate.clone());
    act(&mut game, activate);
    assert!(game.object_view(myr).tapped);
    assert_eq!(game.object_view(myr).toxic, 1);
    assert_eq!(game.state.players[0].life, 18);
    assert_eq!(game.state.players[0].mana[1], 9);
}

#[test]
fn one_artifacts_injector_adds_a_separate_toxic_value_until_detached() {
    let mut game = scenario(PLAYER);
    let bearer = put(&mut game, PLAYER, "Myr Convert", Zone::Battlefield);
    let equipment = put(&mut game, PLAYER, "Prosthetic Injector", Zone::Battlefield);
    start(&mut game, equipment, 0, Some(bearer));
    settle(&mut game);
    assert_eq!(game.object_view(bearer).toxic, 2);
    assert_eq!(stats(&game, bearer), (2, 3));
    game.move_object(equipment, Zone::Exile);
    assert_eq!(game.object_view(bearer).toxic, 1);
    assert_eq!(stats(&game, bearer), (2, 1));
}

#[test]
fn one_artifacts_ichorplate_only_rewards_qualifying_creature_entry_and_live_oil() {
    let mut game = scenario(PLAYER);
    let golem = put(&mut game, PLAYER, "Ichorplate Golem", Zone::Battlefield);
    let creature = native(&mut game, "Predation Steward");
    pass_pair(&mut game);
    assert_eq!(game.counter_count(creature, CounterKind::Oil), 2);
    assert_eq!(stats(&game, creature), (3, 3));
    let mut dry = game.clone();
    dry.pay_counters(creature, &Counters::of(CounterKind::Oil, 2));
    settle(&mut dry);
    assert_eq!(dry.counter_count(creature, CounterKind::Oil), 0);
    assert_eq!(stats(&dry, creature), (2, 2));
    settle(&mut game);
    assert_eq!(game.counter_count(creature, CounterKind::Oil), 3);
    assert_eq!(stats(&game, golem), (2, 3));
    game.add_counter(golem, CounterKind::Oil, 1);
    assert_eq!(stats(&game, golem), (3, 4));
}

#[test]
fn one_artifacts_ribskiff_draws_and_crews_into_a_toxic_attacker() {
    let mut game = scenario(PLAYER);
    let driver = put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    let vehicle = native(&mut game, "Ribskiff");
    settle(&mut game);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
    assert!(!game.object_view(vehicle).is_creature());
    act(
        &mut game,
        Action::AnnounceActivate {
            card: vehicle,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let object = game.object_ref(driver);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert!(game.object_view(vehicle).is_creature());
    assert!(game.object_view(driver).tapped);
    assert_eq!(stats(&game, vehicle), (4, 4));
    assert_eq!(game.object_view(vehicle).toxic, 2);
}

#[test]
fn one_artifacts_graaz_changes_other_creatures_and_forces_juggernaut_attacks() {
    let mut game = scenario(PLAYER);
    let graaz = put(
        &mut game,
        PLAYER,
        "Graaz, Unstoppable Juggernaut",
        Zone::Battlefield,
    );
    let bear = put(&mut game, PLAYER, "Bear Cub", Zone::Battlefield);
    let wall = put(&mut game, RIVAL, "Crystal Barricade", Zone::Battlefield);
    assert_eq!(stats(&game, graaz), (7, 5));
    assert_eq!(stats(&game, bear), (5, 3));
    assert!(game.has_subtype(bear, "Juggernaut") && game.has_subtype(bear, "Bear"));
    assert!(!game.can_block_pair(wall, bear));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: bear });
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: graaz });
    act(&mut game, Action::FinishAttackers);
}

#[test]
fn one_artifacts_zenith_chronicler_counts_first_multicolored_cast_per_caster() {
    let mut game = scenario(PLAYER);
    put(&mut game, PLAYER, "Zenith Chronicler", Zone::Battlefield);
    for expected in [1, 1] {
        let bolt = put(&mut game, PLAYER, "Lightning Helix", Zone::Hand);
        cast(&mut game, bolt, Some(Target::Player(RIVAL)));
        settle(&mut game);
        assert_eq!(game.state.players[1].cards_drawn_this_turn, expected);
    }
    game.state.players[1].mana = [8; 6];
    let bolt = put(&mut game, RIVAL, "Lightning Helix", Zone::Hand);
    game.state.priority = RIVAL;
    cast(&mut game, bolt, Some(Target::Player(PLAYER)));
    settle(&mut game);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn one_artifacts_safehouse_borrows_land_abilities_from_both_graveyards() {
    let mut game = scenario(PLAYER);
    let borrower = put(&mut game, PLAYER, "Mirran Safehouse", Zone::Battlefield);
    let forest = put(&mut game, RIVAL, "Forest", Zone::Graveyard);
    let expanse = put(&mut game, PLAYER, "Terramorphic Expanse", Zone::Graveyard);
    let elf = put(&mut game, PLAYER, "Llanowar Elves", Zone::Graveyard);
    let forest = game.object_ref(forest);
    let expanse = game.object_ref(expanse);
    let list = game.observe(PLAYER).graveyard_borrowed_abilities.unwrap();
    assert!(list.iter().any(|row| row.graveyard == forest));
    assert!(list.iter().any(|row| row.graveyard == expanse));
    assert!(!list.iter().any(|row| row.graveyard.card == elf));
    let mut mana_branch = game.clone();
    choose(&mut mana_branch, |action| {
        matches!(action,
            Action::AnnounceGraveyardBorrowedMana { card, graveyard, production: [0, 0, 0, 0, 1, 0], .. }
                if *card == borrower && *graveyard == forest
        )
    });
    if matches!(mana_branch.state.pending, Pending::PayCosts { .. }) {
        pay(&mut mana_branch);
    }
    assert_eq!(mana_branch.state.players[0].mana[4], 9);
    choose(&mut game, |action| {
        matches!(action,
            Action::AnnounceGraveyardBorrowedAbility { card, graveyard, .. }
                if *card == borrower && *graveyard == expanse
        )
    });
    pay(&mut game);
    pass_pair(&mut game);
    let found = game.state.players[0].library[0];
    search(&mut game, found);
    assert_eq!(game.object_view(borrower).zone, Zone::Graveyard);
    assert_eq!(game.object_view(expanse.card).zone, Zone::Graveyard);
    assert!(game.object_view(found).tapped);
}

#[test]
fn safehouse_checks_donors_and_slots_in_one_pass_per_visit() {
    for n in [16, 128] {
        let mut game = scenario(PLAYER);
        let host = put(&mut game, PLAYER, "Mirran Safehouse", Zone::Battlefield);
        let donors: Vec<_> = (0..n)
            .map(|i| {
                put(
                    &mut game,
                    if i % 2 == 0 { PLAYER } else { RIVAL },
                    "Forest",
                    Zone::Graveyard,
                )
            })
            .collect();
        game.refresh_graveyard_borrowing();
        game.state.borrowed_slots = borrowed_activations::refreshed_slots(&game);
        let old = game.observe(RIVAL).graveyard_borrowed_abilities.unwrap();
        assert_eq!(old.len(), n);
        for (i, row) in old.iter().enumerate() {
            assert_eq!(row.graveyard, game.object_ref(donors[i]));
            if i % 2 == 0 {
                game.record_borrowed_use(game.object_ref(host), row.slot, false);
            }
        }
        let before = game.snapshot();
        Game::limit_next_legality_check(1024 + 64 * n);
        let rows = game
            .check_work(|| {
                ability_evaluation::during_visit(&game, || {
                    game.graveyard_borrowed_ability_views().unwrap()
                })
            })
            .unwrap_or_else(|| panic!("repeated donor or ability scans with {n} lands"));
        assert_eq!(rows.len(), n);
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row.slot, old[i].slot);
            assert_eq!(row.used, i % 2 == 0);
        }
        assert_eq!(
            Some(&rows),
            game.observe(RIVAL).graveyard_borrowed_abilities.as_ref()
        );
        Game::limit_next_legality_check(1024 + 96 * n);
        let refreshed = game
            .check_work(|| {
                ability_evaluation::during_visit(&game, || {
                    borrowed_activations::refreshed_slots(&game)
                })
            })
            .expect("registry refresh must not rescan assigned slots");
        assert_eq!(refreshed, game.state.borrowed_slots);
        assert_eq!(game.snapshot(), before);

        let returned = donors[0];
        game.move_object(returned, Zone::Exile);
        game.refresh_graveyard_borrowing();
        game.move_object(returned, Zone::Graveyard);
        let next = game.observe(RIVAL).graveyard_borrowed_abilities.unwrap();
        assert_ne!(next[0].graveyard, rows[0].graveyard);
        assert!(next[0].slot > rows[n - 1].slot && !next[0].used);
        assert_eq!(&next[1..], &rows[1..]);
        game.restore(&before).unwrap();
        assert_eq!(
            game.observe(RIVAL).graveyard_borrowed_abilities.unwrap(),
            rows
        );
    }
}

#[test]
fn safehouse_lists_each_intrinsic_tap_and_checks_one_named_donor() {
    for n in [16, 128, 512] {
        let mut game = scenario(PLAYER);
        let host = put(&mut game, PLAYER, "Mirran Safehouse", Zone::Battlefield);
        let mut expected = Vec::new();
        for i in 0..n {
            let (owner, name, color) = if i % 2 == 0 {
                (PLAYER, "Forest", 4)
            } else {
                (RIVAL, "Island", 1)
            };
            let card = put(&mut game, owner, name, Zone::Graveyard);
            let mut production = [0; 6];
            production[color] = 1;
            expected.push(Action::AnnounceGraveyardBorrowedMana {
                card: host,
                graveyard: game.object_ref(card),
                ability: Card::intrinsic_mana_activation_index(color),
                counter_payment: Counters::default(),
                production,
            });
        }
        game.refresh_graveyard_borrowing();
        game.state.borrowed_slots = borrowed_activations::refreshed_slots(&game);
        let before = game.snapshot();
        let last = expected.last().unwrap();
        let budget = 8192 + 256 * n;
        Game::limit_next_legality_check(budget);
        let raw = game.check_work(|| game.visit_requested_actions(Some(last), |a| a == *last));
        Game::limit_next_legality_check(budget);
        let menu = game.legal_action_space();
        assert_eq!(
            (raw, menu.manual_actions),
            (Some(true), false),
            "{n} donors"
        );
        let choices: Vec<_> = menu
            .choices
            .iter()
            .filter(|a| matches!(a, Action::AnnounceGraveyardBorrowedMana { .. }))
            .cloned()
            .collect();
        assert_eq!(choices, expected);
        let index = menu.choices.iter().position(|a| a == last).unwrap();
        let mut stale = last.clone();
        if let Action::AnnounceGraveyardBorrowedMana { graveyard, .. } = &mut stale {
            graveyard.generation += 1;
        }
        reject(&mut game, stale);
        assert_eq!(game.snapshot(), before);
        let mut indexed = game.clone();
        indexed.apply_index(PLAYER, game.revision(), index).unwrap();
        act(&mut game, last.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        game.restore(&before).unwrap();
        game.state.objects[host as usize].tapped = true;
        assert!(
            !game
                .legal_actions()
                .iter()
                .any(|action| matches!(action, Action::AnnounceGraveyardBorrowedMana { .. }))
        );
    }
}

#[test]
fn safehouse_sources_share_the_graveyard_index_but_keep_their_own_slots() {
    let mut game = scenario(PLAYER);
    let donor = put(&mut game, PLAYER, "Forest", Zone::Graveyard);
    let sources = (0..128)
        .map(|_| put(&mut game, PLAYER, "Mirran Safehouse", Zone::Battlefield))
        .collect::<Vec<_>>();
    game.refresh_graveyard_borrowing();
    game.state.borrowed_slots = borrowed_activations::refreshed_slots(&game);
    let first = game.object_ref(sources[0]);
    game.record_borrowed_use(first, 0, true);
    Game::limit_next_legality_check(1024 + 128 * sources.len());
    let views = game
        .check_work(|| {
            ability_evaluation::during_visit(&game, || {
                game.graveyard_borrowed_ability_views().unwrap()
            })
        })
        .expect("a single donor with many sources requires shared indexes");
    assert_eq!(views.len(), sources.len());
    for (row, source) in views.iter().zip(sources) {
        assert_eq!(row.source, game.object_ref(source));
        assert_eq!(row.graveyard, game.object_ref(donor));
        assert_eq!(row.slot, 0);
        assert_eq!(row.used, row.source == first);
    }
}

#[test]
fn one_artifacts_jailer_keeps_permanent_cards_in_graves_and_rejects_noncreature_casts() {
    let mut game = scenario(PLAYER);
    let jailer = put(&mut game, RIVAL, "Soulless Jailer", Zone::Battlefield);
    let buried = put(&mut game, PLAYER, "Bear Cub", Zone::Graveyard);
    let shock = put(&mut game, PLAYER, "Shock", Zone::Graveyard);
    game.grant_graveyard_permission(PLAYER, game.object_ref(shock), GraveyardCastKind::Play);
    reject(&mut game, Action::AnnounceCast { card: shock });
    let reanimation = put(&mut game, PLAYER, "Rise of the Dark Realms", Zone::Hand);
    cast(&mut game, reanimation, None);
    settle(&mut game);
    assert_eq!(game.object_view(buried).zone, Zone::Graveyard);
    game.move_object(jailer, Zone::Exile);
    cast(&mut game, shock, Some(Target::Player(RIVAL)));
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 18);
}

#[test]
fn one_artifacts_skitterfang_pays_before_targeting_and_selects_one_keyword() {
    let mut game = scenario(PLAYER);
    let victim = put(&mut game, PLAYER, "Bear Cub", Zone::Battlefield);
    let source = native(&mut game, "Atraxa's Skitterfang");
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Oil), 3);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut declined = game.clone();
    optional(&mut declined, false);
    settle(&mut declined);
    assert_eq!(declined.counter_count(source, CounterKind::Oil), 3);
    optional(&mut game, true);
    assert_eq!(game.counter_count(source, CounterKind::Oil), 2);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    pass_pair(&mut game);
    for (index, flag) in [
        Keywords::FLYING,
        Keywords::VIGILANCE,
        Keywords::DEATHTOUCH,
        Keywords::LIFELINK,
    ]
    .into_iter()
    .enumerate()
    {
        let mut choice = game.clone();
        act(
            &mut choice,
            Action::ChooseKeyword {
                index: index as u16,
            },
        );
        settle(&mut choice);
        assert_eq!(choice.keywords(victim), flag);
    }
}

#[test]
fn one_artifacts_staff_separately_charges_life_and_untaps_with_mana() {
    let mut game = scenario(PLAYER);
    let staff = put(&mut game, PLAYER, "Staff of Compleation", Zone::Battlefield);
    let mine = put(&mut game, PLAYER, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut game, RIVAL, "Bear Cub", Zone::Battlefield);
    game.record_control(game.object_ref(mine), RIVAL, None);
    game.record_control(game.object_ref(theirs), PLAYER, None);
    let mut destroy = game.clone();
    act(
        &mut destroy,
        Action::AnnounceActivate {
            card: staff,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut destroy,
        Action::ChooseTarget {
            target: Target::Card(theirs),
        },
    );
    act(
        &mut destroy,
        Action::ChooseTarget {
            target: Target::Card(mine),
        },
    );
    if matches!(destroy.state.pending, Pending::PayCosts { .. }) {
        pay(&mut destroy);
    }
    settle(&mut destroy);
    assert_eq!(destroy.object_view(mine).zone, Zone::Graveyard);
    assert_eq!(destroy.state.players[0].life, 19);
    let mut tap = game.clone();
    act(&mut tap, mana(staff, 1, [0, 1, 0, 0, 0, 0]));
    assert_eq!(tap.state.players[0].life, 18);
    assert_eq!(tap.state.players[0].mana[1], 9);
    start(&mut tap, staff, 4, None);
    settle(&mut tap);
    assert!(!tap.object_view(staff).tapped);
    let mut proliferate = game.clone();
    proliferate.state.players[1].poison_counters = 1;
    start(&mut proliferate, staff, 2, None);
    pass_pair(&mut proliferate);
    act(
        &mut proliferate,
        Action::ProliferatePlayer { player: RIVAL },
    );
    act(&mut proliferate, Action::FinishProliferate);
    assert_eq!(proliferate.state.players[1].poison_counters, 2);
    assert_eq!(proliferate.state.players[0].life, 17);
    start(&mut game, staff, 3, None);
    settle(&mut game);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[0].life, 16);
}

#[test]
fn one_artifacts_monument_counts_distinct_qualified_names_and_keeps_its_form() {
    let mut game = scenario(PLAYER);
    let monument = put(
        &mut game,
        PLAYER,
        "Monument to Perfection",
        Zone::Battlefield,
    );
    for name in [
        "Forest",
        "Forest",
        "Island",
        "Mountain",
        "Swamp",
        "Plains",
        "The Fair Basilica",
        "The Surgical Bay",
        "The Dross Pits",
        "Terramorphic Expanse",
    ] {
        put(&mut game, PLAYER, name, Zone::Battlefield);
    }
    let sphere = put(&mut game, PLAYER, "The Hunter Maze", Zone::Library);
    let rejected = put(&mut game, PLAYER, "Terramorphic Expanse", Zone::Library);
    let activate = Action::AnnounceActivate {
        card: monument,
        ability: 1,
        counter_payment: Counters::default(),
    };
    reject(&mut game, activate.clone());
    start(&mut game, monument, 0, None);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: rejected });
    search(&mut game, sphere);
    assert_eq!(game.object_view(sphere).zone, Zone::Hand);
    act(&mut game, Action::PlayLand { card: sphere });
    act(&mut game, activate);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, monument), (9, 9));
    assert_eq!(game.object_view(monument).toxic, 9);
    assert!(game.keywords(monument).contains(Keywords::INDESTRUCTIBLE));
    assert!(game.has_subtype(monument, "Phyrexian") && game.has_subtype(monument, "Construct"));
    assert!(!game.printed_abilities_available(monument));
}

#[test]
fn one_artifacts_sword_combat_grants_exiled_plays_and_an_additional_land_play() {
    let mut game = scenario(PLAYER);
    let bearer = put(&mut game, PLAYER, "Bear Cub", Zone::Battlefield);
    let sword = put(
        &mut game,
        PLAYER,
        "Sword of Forge and Frontier",
        Zone::Battlefield,
    );
    let first = put(&mut game, PLAYER, "Forest", Zone::Library);
    let second = put(&mut game, PLAYER, "Island", Zone::Library);
    let ordinary = put(&mut game, PLAYER, "Plains", Zone::Hand);
    start(&mut game, sword, 0, Some(bearer));
    settle(&mut game);
    assert_eq!(stats(&game, bearer), (4, 4));
    assert!(
        game.keywords(bearer)
            .contains(Keywords::PROTECTION_RED.union(Keywords::PROTECTION_GREEN))
    );
    let source = game.damage_source(bearer);
    game.apply_damage_batch(&[DamageEvent {
        source,
        target: Target::Player(RIVAL),
        amount: 4,
        combat: true,
        preventable: true,
    }]);
    assert!(!game.advance_replacements(false));
    game.state_based_actions();
    game.prepare_triggers();
    game.move_object(sword, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    assert_eq!(game.object_view(second).zone, Zone::Exile);
    act(&mut game, Action::PlayLand { card: ordinary });
    act(&mut game, Action::PlayLand { card: first });
    reject(&mut game, Action::PlayLand { card: second });
    assert_eq!(game.object_view(first).zone, Zone::Battlefield);
}

#[test]
fn one_artifacts_inherited_prism_and_expanse_keep_their_native_costs_and_entry() {
    let mut game = scenario(PLAYER);
    let prism = native(&mut game, "Prophetic Prism");
    settle(&mut game);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
    choose(&mut game, |action| {
        matches!(action,
            Action::ActivateMana { card, production: [1, 0, 0, 0, 0, 0], payment, .. }
                if *card == prism && payment[5] == 1
        )
    });
    assert_eq!(game.state.players[0].mana[0], 9);
    assert!(game.object_view(prism).tapped);
    let expanse = put(&mut game, PLAYER, "Terramorphic Expanse", Zone::Hand);
    act(&mut game, Action::PlayLand { card: expanse });
    start(&mut game, expanse, 0, None);
    pass_pair(&mut game);
    let found = game.state.players[0].library[0];
    search(&mut game, found);
    assert_eq!(game.object_view(expanse).zone, Zone::Graveyard);
    assert_eq!(game.object_view(found).zone, Zone::Battlefield);
    assert!(game.object_view(found).tapped);
}

#[test]
fn one_artifacts_masticore_discards_before_its_exact_mana_value_destruction_trigger() {
    let mut game = scenario(PLAYER);
    let source = put(&mut game, PLAYER, "Argentum Masticore", Zone::Battlefield);
    let card = put(&mut game, PLAYER, "Bear Cub", Zone::Hand);
    let legal = put(&mut game, RIVAL, "Swiftfoot Boots", Zone::Battlefield);
    let too_large = put(&mut game, RIVAL, "Hill Giant", Zone::Battlefield);
    let land = put(&mut game, RIVAL, "Forest", Zone::Battlefield);
    assert!(
        game.keywords(source)
            .contains(Keywords::FIRST_STRIKE.union(Keywords::PROTECTION_MULTICOLORED))
    );
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    pass_pair(&mut game);
    let mut decline = game.clone();
    optional(&mut decline, false);
    settle(&mut decline);
    assert_eq!(decline.object_view(source).zone, Zone::Graveyard);
    optional(&mut game, true);
    act(&mut game, Action::Discard { card });
    assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    for invalid in [land, too_large, source] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(legal),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(legal).zone, Zone::Graveyard);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
}

#[test]
fn one_artifacts_sylex_reads_last_oil_for_destruction_and_pays_from_multiple_permanents() {
    let mut game = scenario(PLAYER);
    let source = put(&mut game, PLAYER, "The Filigree Sylex", Zone::Battlefield);
    let artifact_land = put(&mut game, RIVAL, "Scene of the Crime", Zone::Battlefield);
    let treasure = Card::from_catalogue_id(5302);
    game.create_tokens(RIVAL, treasure, 1, false);
    let token = game.controlled_token_ids(RIVAL).next().unwrap();
    let mut zero = game.clone();
    start(&mut zero, source, 1, None);
    settle(&mut zero);
    assert_eq!(zero.object_view(artifact_land).zone, Zone::Battlefield);
    assert!(!zero.on_battlefield(token));
    let low = put(&mut game, RIVAL, "Candy Trail", Zone::Battlefield);
    start(&mut game, source, 0, None);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Oil), 1);
    game.state.objects[source as usize].tapped = false;
    let mut one = game.clone();
    start(&mut one, source, 1, None);
    settle(&mut one);
    assert_eq!(one.object_view(low).zone, Zone::Graveyard);
    assert!(one.on_battlefield(token));

    let bearer = put(&mut game, PLAYER, "Forest", Zone::Battlefield);
    game.add_counter(source, CounterKind::Oil, 3);
    game.add_counter(bearer, CounterKind::Oil, 6);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 2,
            counter_payment: Counters::default(),
        },
    );
    let target = Action::ChooseTarget {
        target: Target::Player(RIVAL),
    };
    if game.legal_actions().contains(&target) {
        act(&mut game, target.clone());
    }
    for id in [source; 4].into_iter().chain([bearer; 6]) {
        let object = game.object_ref(id);
        act(
            &mut game,
            Action::ChooseCreatureCounterCost {
                object,
                counter: CounterKind::Oil,
            },
        );
    }
    if game.legal_actions().contains(&target) {
        act(&mut game, target);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(bearer, CounterKind::Oil), 0);
    assert_eq!(game.state.players[1].life, 10);
}

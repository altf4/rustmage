use crate::support::*;
use rustmage as _;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const BOTH_PLAYERS: [Player; 2] = [Player::P0, Player::P1];
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];
const BLUE: Mana = [0, 1, 0, 0, 0, 0];

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(game, activation(card, ability));
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn mana_action(card: CardId, ability: u16, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}

fn add_mana(game: &mut Game, source: CardId, ability: u16, production: Mana) {
    let action = mana_action(source, ability, production);
    if game.legal_actions().contains(&action) {
        act(game, action);
    } else {
        act(
            game,
            Action::AnnounceMana {
                card: source,
                ability,
                counter_payment: Counters::default(),
                production,
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(game);
        }
    }
}

fn reach(game: &mut Game, wanted: impl Fn(&Game) -> bool) {
    for _ in 0..80 {
        if wanted(game) {
            return;
        }
        choose(game, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::FinishTargets
                    | Action::FinishBlockers
                    | Action::FinishAttackers
            )
        });
    }
    panic!("expected decision was not reached");
}

fn reach_action(game: &mut Game, action: &Action) {
    reach(game, |g| g.legal_actions().contains(action));
}

fn crew(game: &mut Game, vehicle: CardId, crewers: &[CardId]) {
    assert!(!game.is_creature(vehicle));
    activate(game, vehicle, 0, None);
    reject(game, Action::FinishCrew);
    for &id in crewers {
        act(
            game,
            Action::ChooseCrewer {
                object: game.object_ref(id),
            },
        );
    }
    act(game, Action::FinishCrew);
    settle(game);
    assert!(game.is_creature(vehicle));
    for &id in crewers {
        assert!(game.object_view(id).tapped);
    }
}

fn attack(game: &mut Game, card: CardId) {
    reach(game, |g| g.state.pending == Pending::Attackers);
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

fn discard(game: &mut Game, card: CardId) {
    let action = Action::Discard { card };
    reach_action(game, &action);
    act(game, action);
}

#[test]
fn checklands_check_each_friendly_subtype_and_offer_exact_colors() {
    for player in BOTH_PLAYERS {
        for (name, first, second, colors) in [
            ("Dragonskull Summit", "Swamp", "Mountain", [2, 3]),
            ("Drowned Catacomb", "Island", "Swamp", [1, 2]),
            ("Glacial Fortress", "Plains", "Island", [0, 1]),
            ("Rootbound Crag", "Mountain", "Forest", [3, 4]),
            ("Sunpetal Grove", "Forest", "Plains", [4, 0]),
        ] {
            for friendly in [None, Some(first), Some(second)] {
                let mut game = scenario(player);
                game.clear_step_mana(false, false);
                put(&mut game, player.other(), first, Zone::Battlefield);
                if let Some(land) = friendly {
                    put(&mut game, player, land, Zone::Battlefield);
                }
                let source = put(&mut game, player, name, Zone::Hand);
                act(&mut game, Action::PlayLand { card: source });
                assert_eq!(
                    game.object_view(source).tapped,
                    friendly.is_none(),
                    "{name}"
                );
                for color in 0..6 {
                    let mut production = [0; 6];
                    production[color] = 1;
                    let mut fork = game.clone();
                    if friendly.is_some() && colors.contains(&color) {
                        add_mana(&mut fork, source, 0, production);
                        assert_eq!(
                            fork.observe(player).players[player.index()].mana,
                            production
                        );
                    } else {
                        reject(&mut fork, mana_action(source, 0, production));
                    }
                }
            }
        }
    }
}

#[test]
fn illusion_sacrifices_for_a_spell_and_pirate_requires_two_blockers() {
    for player in BOTH_PLAYERS {
        let mut game = scenario(player);
        let illusion = put(
            &mut game,
            player,
            "@token/xln-jace-illusion",
            Zone::Battlefield,
        );
        let staff = put(&mut game, player, "Icy Manipulator", Zone::Battlefield);
        activate(&mut game, staff, 0, Some(Target::Card(illusion)));
        settle(&mut game);
        assert!(game.object_view(illusion).tapped);
        assert!(game.on_battlefield(illusion));

        let shock = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, shock, Some(Target::Card(illusion)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.object_view(illusion).zone, Zone::Outside);
        assert_eq!(game.state.stack.len(), 1);
        settle(&mut game);

        let pirate = put(
            &mut game,
            player,
            "@token/xln-pirate-menace",
            Zone::Battlefield,
        );
        let first = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let second = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        attack(&mut game, pirate);
        reach(&mut game, |g| g.state.pending == Pending::Blockers);
        act(
            &mut game,
            Action::Block {
                blocker: first,
                attacker: pirate,
            },
        );
        reject(&mut game, Action::FinishBlockers);
        act(
            &mut game,
            Action::Block {
                blocker: second,
                attacker: pirate,
            },
        );
        act(&mut game, Action::FinishBlockers);
    }
}

#[test]
fn dreadnought_and_schooner_crew_with_printed_stats_and_vigilance() {
    for player in BOTH_PLAYERS {
        for (name, crewer_name, toughness, vigilance) in [
            ("Dusk Legion Dreadnought", "Bear Cub", 6, true),
            ("Sleek Schooner", "Elvish Mystic", 3, false),
        ] {
            let mut game = scenario(player);
            let vehicle = put(&mut game, player, name, Zone::Battlefield);
            let crewer = put(&mut game, player, crewer_name, Zone::Battlefield);
            crew(&mut game, vehicle, &[crewer]);
            let stats = game.stats(vehicle);
            assert_eq!((stats.power, stats.toughness), (4, toughness));
            attack(&mut game, vehicle);
            assert_eq!(game.object_view(vehicle).tapped, !vigilance);
            reach(&mut game, |g| {
                g.state.turn > 3 && g.state.step == Step::Main1
            });
            assert!(!game.is_creature(vehicle));
            assert_eq!(game.state.players[player.other().index()].life, 16);
        }
    }
}

#[test]
fn flagship_buffs_friendly_pirates_and_its_combat_damage_forces_the_defender_to_discard() {
    for player in BOTH_PLAYERS {
        let mut game = scenario(player);
        let flagship = put(&mut game, player, "Fell Flagship", Zone::Battlefield);
        let pirate = put(
            &mut game,
            player,
            "@token/xln-pirate-menace",
            Zone::Battlefield,
        );
        let rival = put(
            &mut game,
            player.other(),
            "@token/xln-pirate-menace",
            Zone::Battlefield,
        );
        let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let victim = put(&mut game, player.other(), "Island", Zone::Hand);
        let friendly = put(&mut game, player, "Swamp", Zone::Hand);
        assert_eq!(game.stats(pirate).power, 3);
        assert_eq!(game.stats(rival).power, 2);
        assert_eq!(game.stats(bear).power, 2);
        crew(&mut game, flagship, &[pirate]);
        attack(&mut game, flagship);
        discard(&mut game, victim);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
        assert_eq!(game.object_view(friendly).zone, Zone::Hand);
        assert_eq!(game.state.players[player.other().index()].life, 17);
    }
}

#[test]
fn caravel_grows_from_a_friendly_creature_exploring_before_it_crews() {
    for player in BOTH_PLAYERS {
        let mut game = scenario(player);
        let caravel = put(&mut game, player, "Shadowed Caravel", Zone::Battlefield);
        let hostile = put(
            &mut game,
            player.other(),
            "Shadowed Caravel",
            Zone::Battlefield,
        );
        let explorer = put(&mut game, player, "Merfolk Branchwalker", Zone::Hand);
        let land = put(&mut game, player, "Island", Zone::Library);
        cast(&mut game, explorer, None);
        settle(&mut game);
        assert_eq!(game.object_view(land).zone, Zone::Hand);
        assert_eq!(game.object_view(caravel).counters.plus_one, 1);
        assert_eq!(game.object_view(hostile).counters.plus_one, 0);
        let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        crew(&mut game, caravel, &[bear]);
        let stats = game.stats(caravel);
        assert_eq!((stats.power, stats.toughness), (3, 3));
    }
}

#[test]
fn galleon_returns_fresh_at_end_of_combat_and_foothold_pays_for_all_four_abilities() {
    for player in BOTH_PLAYERS {
        let mut game = scenario(player);
        let galleon = put(&mut game, player, "Conqueror's Galleon", Zone::Battlefield);
        let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let old = game.object_ref(galleon);
        crew(&mut game, galleon, &[first, second]);
        let stats = game.stats(galleon);
        assert_eq!((stats.power, stats.toughness), (2, 10));
        attack(&mut game, galleon);
        settle(&mut game);
        let mut departed = game.clone();
        departed.move_object(galleon, Zone::Graveyard);
        reach(&mut departed, |g| g.state.step == Step::Main2);
        assert_eq!(departed.object_view(galleon).zone, Zone::Graveyard);

        game.change_controller(old, player.other());
        reach(&mut game, |g| g.state.step == Step::Main2);
        let back = game.object_view(galleon);
        assert_eq!(back.name, "Conqueror's Foothold");
        assert_eq!(back.controller, player);
        assert!(!back.tapped);
        assert_ne!(back.reference, old);

        let mut mana = game.clone();
        add_mana(&mut mana, galleon, 0, COLORLESS);
        assert_eq!(mana.observe(player).players[player.index()].mana, COLORLESS);

        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 8];
        let land = put(&mut game, player, "Island", Zone::Library);
        let mut loot = game.clone();
        activate(&mut loot, galleon, 1, None);
        discard(&mut loot, land);
        assert_eq!(loot.object_view(land).zone, Zone::Graveyard);

        let mut draw = game.clone();
        activate(&mut draw, galleon, 2, None);
        settle(&mut draw);
        assert_eq!(draw.object_view(land).zone, Zone::Hand);

        let own = put(&mut game, player, "Forest", Zone::Graveyard);
        let rival = put(&mut game, player.other(), "Swamp", Zone::Graveyard);
        act(&mut game, activation(galleon, 3));
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(rival),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(own),
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(own).zone, Zone::Hand);
    }
}

#[test]
fn dagger_gives_opponent_defenders_and_can_transform_after_equipped_damage() {
    for player in BOTH_PLAYERS {
        let mut game = scenario(player);
        let opponent = player.other();
        let face = put(&mut game, player, "Dowsing Dagger", Zone::Hand);
        let carrier = put(&mut game, player, "Wind Drake", Zone::Battlefield);
        cast(&mut game, face, None);
        let choose_player = Action::ChooseTarget {
            target: Target::Player(opponent),
        };
        reach_action(&mut game, &choose_player);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player),
            },
        );
        act(&mut game, choose_player);
        settle(&mut game);
        let plants: Vec<_> = game.controlled_token_ids(opponent).collect();
        assert_eq!(plants.len(), 2);
        for plant in plants {
            let view = game.object_view(plant);
            assert_eq!(view.card, Card::from_catalogue_id(17204));
            assert_eq!(view.owner, opponent);
            assert!(view.keywords.contains(Keywords::DEFENDER));
        }

        activate(&mut game, face, 0, Some(Target::Card(carrier)));
        settle(&mut game);
        assert_eq!(game.stats(carrier).power, 4);
        assert_eq!(game.stats(carrier).toughness, 3);
        attack(&mut game, carrier);
        let accept = Action::ChooseOptional { accept: true };
        reach_action(&mut game, &accept);
        let mut declined = game.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        settle(&mut declined);
        assert_eq!(declined.object_view(face).name, "Dowsing Dagger");
        act(&mut game, accept);
        settle(&mut game);
        assert_eq!(game.object_view(face).name, "Lost Vale");
        assert_eq!(game.stats(carrier).power, 2);
        assert_eq!(game.state.players[opponent.index()].life, 16);
        let three_blue = [0, 3, 0, 0, 0, 0];
        game.clear_step_mana(false, false);
        reject(&mut game, mana_action(face, 0, [0, 1, 1, 1, 0, 0]));
        add_mana(&mut game, face, 0, three_blue);
        assert_eq!(
            game.observe(player).players[player.index()].mana,
            three_blue
        );
    }
}

#[test]
fn firecannon_deals_two_and_untaps_for_an_actual_upkeep_discard() {
    for player in BOTH_PLAYERS {
        let mut game = scenario(player);
        let cannon = put(&mut game, player, "Elaborate Firecannon", Zone::Battlefield);
        let land = put(&mut game, player, "Island", Zone::Hand);
        activate(&mut game, cannon, 0, Some(Target::Player(player.other())));
        settle(&mut game);
        assert_eq!(game.state.players[player.other().index()].life, 18);
        assert!(game.object_view(cannon).tapped);
        let decline = Action::DeclineResolutionMana;
        reach_action(&mut game, &decline);
        assert_eq!(game.actor(), Some(player));
        assert_eq!(game.state.step, Step::Upkeep);
        assert!(game.object_view(cannon).tapped);

        let mut declined = game.clone();
        act(&mut declined, decline);
        settle(&mut declined);
        assert!(declined.object_view(cannon).tapped);
        assert_eq!(declined.object_view(land).zone, Zone::Hand);

        let object = game.object_ref(land);
        act(&mut game, Action::ChooseAdditionalCost { object });
        choose(&mut game, |a| matches!(a, Action::PayResolutionMana { .. }));
        settle(&mut game);
        assert_eq!(game.object_view(land).zone, Zone::Graveyard);
        assert!(!game.object_view(cannon).tapped);
    }
}

fn choose_type(game: &mut Game, name: &str) {
    let action = Action::ChooseEntryValue {
        value: EntryChoiceValue::CreatureType(CreatureType::printed(name)),
    };
    reach_action(game, &action);
    act(game, action);
    settle(game);
}

#[test]
fn deck_mana_types_use_the_source_restriction_without_changing_legal_choices() {
    let player = Player::P1;
    let crest = "Kolvori, God of Kinship // The Ringhart Crest";
    let cards = [
        "Llanowar Elves",
        "Llanowar Elves",
        "Boggart Mischief",  // Kindred Enchantment — Goblin
        "Three Tree Mascot", // changeling
        "Forest",
    ]
    .map(|name| Card::from_name(name).unwrap());
    for name in [
        "Cavern of Souls",
        "Unclaimed Territory",
        "Secluded Courtyard",
        "Pillar of Origins",
        crest,
        "Eclipsed Realms",
        "Three Tree City",
    ] {
        let mut game = scenario(player);
        let card = put(&mut game, player, name, Zone::Hand);
        match name {
            "Pillar of Origins" => cast(&mut game, card, None),
            n if n == crest => {
                act(&mut game, Action::AnnounceBack { card });
                pay(&mut game);
            }
            _ => act(&mut game, Action::PlayLand { card }),
        }
        // Merfolk is a legal choice for every source, absent from the list.
        let other = Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::printed("Merfolk")),
        };
        reach_action(&mut game, &other);
        let view = game.observe(player);
        let prompt = view.entry_value.as_ref().unwrap();
        let expected: &[&str] = match name {
            "Eclipsed Realms" => &["Elf", "Goblin"],
            "Three Tree City" => &[], // counts permanents, no spending restriction
            _ => &["Druid", "Elf", "Shapeshifter"],
        };
        assert_eq!(
            prompt.deck_mana_types(cards),
            expected
                .iter()
                .map(|s| CreatureType::printed(s))
                .collect::<Vec<_>>(),
            "{name}"
        );
        assert!(prompt.deck_mana_types([Card::Forest]).is_empty());
        if name == "Cavern of Souls" {
            // She-Hulk is a modal option. Both Ifrit and Dread Osseosaur
            // require transforming, even though Clive is already a creature.
            let faces = [
                "Jennifer Walters",
                "Visage of Dread",
                "Clive, Ifrit's Dominant",
            ]
            .map(|s| Card::from_name(s).unwrap());
            assert_eq!(
                prompt.deck_mana_types(faces),
                ["Advisor", "Gamma", "Hero", "Human", "Noble", "Warrior"]
                    .map(CreatureType::printed)
            );
        }
        assert_eq!(game.observe(player).actions, view.actions);
        act(&mut game, other);
    }
}

#[test]
fn pillar_and_territory_mana_pay_only_for_creatures_of_the_chosen_type() {
    for player in BOTH_PLAYERS {
        for (name, is_land) in [("Pillar of Origins", false), ("Unclaimed Territory", true)] {
            let mut game = scenario(player);
            let source = put(&mut game, player, name, Zone::Hand);
            if is_land {
                act(&mut game, Action::PlayLand { card: source });
            } else {
                cast(&mut game, source, None);
            }
            choose_type(&mut game, "Merfolk");
            game.clear_step_mana(false, false);
            if is_land {
                let mut unrestricted = game.clone();
                add_mana(&mut unrestricted, source, 0, COLORLESS);
                assert_eq!(
                    unrestricted.observe(player).players[player.index()].mana,
                    COLORLESS
                );
                assert!(unrestricted.observe(player).mana_lots.is_empty());
            }
            add_mana(&mut game, source, u16::from(is_land), BLUE);
            assert_eq!(game.observe(player).mana_lots[0].amounts, BLUE);
            game.move_object(source, Zone::Graveyard);

            let matching = put(&mut game, player, "Mist-Cloaked Herald", Zone::Hand);
            let spell = put(&mut game, player, "Opt", Zone::Hand);
            let creature = put(&mut game, player, "Spectral Sailor", Zone::Hand);
            let equipment = put(&mut game, player, "Bonesplitter", Zone::Battlefield);
            put(&mut game, player, "Bear Cub", Zone::Battlefield);
            reject(&mut game, Action::AnnounceCast { card: spell });
            reject(&mut game, Action::AnnounceCast { card: creature });
            reject(&mut game, activation(equipment, 0));
            cast(&mut game, matching, None);
            settle(&mut game);
            assert!(game.on_battlefield(matching));
            assert!(game.observe(player).mana_lots.is_empty());
        }
    }
}

#[test]
fn amulet_reduces_instant_cost_and_wellspring_copies_a_blue_spell() {
    for player in BOTH_PLAYERS {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Primal Amulet", Zone::Battlefield);
        let old = game.object_ref(source);
        game.add_counter(source, CounterKind::Charge, 3);
        game.add_counter(source, CounterKind::PlusOne, 1);

        game.state.players[player.index()].mana = BLUE;
        let first = put(&mut game, player, "Disperse", Zone::Hand);
        let second = put(&mut game, player, "Disperse", Zone::Hand);
        let rival = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let other = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        cast(&mut game, first, Some(Target::Card(rival)));
        let accept = Action::ChooseOptional { accept: true };
        reach_action(&mut game, &accept);
        act(&mut game, Action::ChooseOptional { accept: false });
        settle(&mut game);
        assert_eq!(game.counter_count(source, CounterKind::Charge), 4);
        assert_eq!(game.object_view(rival).zone, Zone::Hand);

        game.state.players[player.index()].mana = BLUE;
        cast(&mut game, second, Some(Target::Card(other)));
        reach_action(&mut game, &accept);
        assert_eq!(game.counter_count(source, CounterKind::Charge), 5);
        act(&mut game, accept);
        settle(&mut game);
        assert_eq!(game.object_ref(source), old);
        assert_eq!(game.object_view(source).name, "Primal Wellspring");
        assert_eq!(game.counter_count(source, CounterKind::Charge), 0);
        assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);

        add_mana(&mut game, source, 0, BLUE);
        game.move_object(source, Zone::Graveyard);
        game.state.players[player.index()].mana[5] = 2;
        let divination = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, divination, None);
        let before = game.state.players[player.index()].cards_drawn_this_turn;
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            before + 4
        );
    }
}

#[test]
fn totem_scries_then_exiles_itself_for_both_graveyards() {
    for player in BOTH_PLAYERS {
        let mut game = scenario(player);
        let totem = put(&mut game, player, "Sentinel Totem", Zone::Hand);
        let top = put(&mut game, player, "Island", Zone::Library);
        let ours = put(&mut game, player, "Bear Cub", Zone::Graveyard);
        let theirs = put(&mut game, player.other(), "Opt", Zone::Graveyard);
        cast(&mut game, totem, None);
        let bottom = Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        };
        reach_action(&mut game, &bottom);
        act(&mut game, bottom);
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].library.first(),
            Some(&top)
        );
        activate(&mut game, totem, 0, None);
        assert_eq!(game.object_view(totem).zone, Zone::Exile);
        assert_eq!(game.object_view(ours).zone, Zone::Graveyard);
        assert_eq!(game.object_view(theirs).zone, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.object_view(ours).zone, Zone::Exile);
        assert_eq!(game.object_view(theirs).zone, Zone::Exile);
    }
}

#[test]
fn compass_finds_a_basic_and_counts_seven_lands_again_before_transforming_into_spires() {
    for player in BOTH_PLAYERS {
        let mut game = scenario(player);
        let compass = put(&mut game, player, "Thaumatic Compass", Zone::Battlefield);
        let basic = put(&mut game, player, "Island", Zone::Library);
        let nonbasic = put(&mut game, player, "Glacial Fortress", Zone::Library);
        activate(&mut game, compass, 0, None);
        let search = Action::ChooseSearch { card: basic };
        reach_action(&mut game, &search);
        reject(&mut game, Action::ChooseSearch { card: nonbasic });
        act(&mut game, search);
        if game.legal_actions().contains(&Action::FinishSearch) {
            act(&mut game, Action::FinishSearch);
        }
        settle(&mut game);
        assert_eq!(game.object_view(basic).zone, Zone::Hand);
        for _ in 0..6 {
            put(&mut game, player, "Forest", Zone::Battlefield);
        }
        let mut short = game.clone();
        reach(&mut short, |g| g.state.turn > 3);
        assert_eq!(short.object_view(compass).name, "Thaumatic Compass");

        let seventh = put(&mut game, player, "Island", Zone::Battlefield);
        reach(&mut game, |g| {
            g.state.step == Step::End && !g.state.stack.is_empty()
        });
        let mut lost_land = game.clone();
        lost_land.move_object(seventh, Zone::Graveyard);
        settle(&mut lost_land);
        assert_eq!(lost_land.object_view(compass).name, "Thaumatic Compass");
        settle(&mut game);
        assert_eq!(game.object_view(compass).name, "Spires of Orazca");

        let attacker = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let still_home = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        reach(&mut game, |g| {
            g.state.active == player.other() && g.state.step == Step::Main1
        });
        attack(&mut game, attacker);
        game.untap_objects(&[compass], untap_rules::UntapCause::Effect);
        reach_action(&mut game, &activation(compass, 1));
        act(&mut game, activation(compass, 1));
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(still_home),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(attacker),
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        settle(&mut game);
        assert!(!game.object_view(attacker).tapped);
        reach(&mut game, |g| g.state.step == Step::Main2);
        assert_eq!(game.state.players[player.index()].life, 20);
    }
}

#[test]
fn banner_buffs_and_draws_for_the_chosen_creature_type() {
    for player in BOTH_PLAYERS {
        let mut game = scenario(player);
        let banner = put(&mut game, player, "Vanquisher's Banner", Zone::Hand);
        let friendly = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let rival = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        cast(&mut game, banner, None);
        choose_type(&mut game, "Bear");
        assert_eq!(game.stats(friendly).power, 3);
        assert_eq!(game.stats(rival).power, 2);
        for (name, expected_draws, target) in [
            ("Spectral Sailor", 0, None),
            ("Nameless Inversion", 0, Some(Target::Card(rival))),
            ("Grizzly Bears", 1, None),
            ("Universal Automaton", 2, None),
        ] {
            let spell = put(&mut game, player, name, Zone::Hand);
            cast(&mut game, spell, target);
            settle(&mut game);
            assert_eq!(
                game.state.players[player.index()].cards_drawn_this_turn,
                expected_draws
            );
        }
    }
}

#[test]
fn canonical_prying_blade_produces_spendable_treasure_on_actual_combat_damage() {
    let player = Player::P0;
    let mut game = scenario(player);
    let blade = put(&mut game, player, "Prying Blade", Zone::Battlefield);
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    activate(&mut game, blade, 0, Some(Target::Card(attacker)));
    settle(&mut game);
    assert_eq!(game.stats(attacker).power, 3);
    attack(&mut game, attacker);
    reach(&mut game, |g| {
        g.controlled_token_ids(player).next().is_some()
    });
    let treasure = game.controlled_token_ids(player).next().unwrap();
    assert_eq!(
        game.object_view(treasure).card,
        Card::from_catalogue_id(5302)
    );
    assert_eq!(game.state.players[player.other().index()].life, 17);
    add_mana(&mut game, treasure, 0, BLUE);
    assert!(!game.on_battlefield(treasure));
    assert_eq!(game.observe(player).players[player.index()].mana, BLUE);
}

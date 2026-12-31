//! Actual-card scenarios for BFZ landfall, Rally, and Awaken.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn play_land(game: &mut Game, p: Player, name: &str) -> CardId {
    let land = put(game, p, name, Zone::Hand);
    act(game, Action::PlayLand { card: land });
    land
}

fn aim(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

#[test]
fn rally_resolves_for_self_or_another_ally_and_grants_keywords_to_non_allies() {
    let p = Player::P0;
    let q = p.other();
    for (name, keyword) in [
        ("Chasm Guide", Keywords::HASTE),
        ("Firemantle Mage", Keywords::MENACE),
        ("Ondu Champion", Keywords::TRAMPLE),
    ] {
        let mut game = scenario(p);
        let ally = put(&mut game, p, name, Zone::Hand);
        let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, q, "Grizzly Bears", Zone::Battlefield);
        cast(&mut game, ally, None);
        settle(&mut game);
        assert!(game.keywords(ally).contains(keyword), "{name}");
        assert!(game.keywords(bear).contains(keyword), "{name}");
        assert!(!game.keywords(enemy).contains(keyword), "{name}");
        let late = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        assert!(!game.keywords(late).contains(keyword), "{name}");
        let changeling = put(&mut game, p, "Universal Automaton", Zone::Hand);
        cast(&mut game, changeling, None);
        settle(&mut game);
        assert!(game.keywords(late).contains(keyword), "{name}");
        assert!(game.keywords(changeling).contains(keyword), "{name}");
        game.finish_cleanup();
        for card in [ally, bear, late, changeling] {
            assert!(!game.keywords(card).contains(keyword), "{name}");
        }
    }
}

#[test]
fn kalastria_healer_drains_on_each_of_its_controllers_ally_entries() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    for (name, expected) in [
        ("Kalastria Healer", 1),
        ("Bear Cub", 1),
        ("Universal Automaton", 2),
        ("Reckless Cohort", 3),
    ] {
        let card = put(&mut game, p, name, Zone::Hand);
        cast(&mut game, card, None);
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].life, 20 + expected);
        assert_eq!(game.state.players[q.index()].life, 20 - expected);
    }
    assert_eq!(game.state.players[q.index()].damage_received_this_turn, 0);
}

#[test]
fn akoum_firebird_pays_to_return_from_the_graveyard_and_must_attack() {
    let p = Player::P1;
    let mut game = scenario(p);
    let bird = put(&mut game, p, "Akoum Firebird", Zone::Graveyard);
    play_land(&mut game, p, "Mountain");
    passes(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    assert_eq!(declined.object_view(bird).zone, Zone::Graveyard);
    let pay = Action::PayResolutionMana {
        payment: [0, 0, 0, 2, 0, 4],
    };
    reject(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 5],
        },
    );
    act(&mut game, pay);
    settle(&mut game);
    assert_eq!(stats(&game, bird), (3, 3));
    assert!(
        game.keywords(bird)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    passes(&mut game);
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: bird });
    act(&mut game, Action::FinishAttackers);
}

#[test]
fn hellkite_and_overseer_distinguish_the_named_basic_land_types_even_after_departure() {
    let p = Player::P0;
    let q = p.other();
    for (name, matching, is_dragon) in [
        ("Akoum Hellkite", "Mountain", true),
        ("Guul Draz Overseer", "Swamp", false),
    ] {
        for (land_name, departed) in [("Forest", false), (matching, false), (matching, true)] {
            let mut game = scenario(p);
            let source = put(&mut game, p, name, Zone::Battlefield);
            let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
            let enemy = put(&mut game, q, "Grizzly Bears", Zone::Battlefield);
            let land = play_land(&mut game, p, land_name);
            if is_dragon {
                aim(&mut game, Target::Player(q));
            }
            if departed {
                game.move_object(land, Zone::Graveyard);
            }
            settle(&mut game);
            let bonus = if land_name == matching { 2 } else { 1 };
            assert!(game.keywords(source).contains(Keywords::FLYING));
            assert_eq!(stats(&game, enemy), (2, 2));
            if is_dragon {
                assert_eq!(game.state.players[q.index()].life, 20 - bonus);
                assert_eq!(
                    game.state.players[q.index()].damage_received_this_turn,
                    u128::try_from(bonus).unwrap()
                );
            } else {
                assert_eq!(stats(&game, bear), (2 + bonus, 2));
                assert_eq!(stats(&game, source), (3, 4));
            }
        }
    }
}

#[test]
fn tunneling_geopede_deals_damage_only_on_its_controllers_land_entries() {
    let p = Player::P1;
    let q = p.other();
    let mut own_entry = scenario(p);
    let mut enemy_entry = scenario(q);
    for (game, actor, expected) in [(&mut own_entry, p, 1), (&mut enemy_entry, q, 0)] {
        put(game, p, "Tunneling Geopede", Zone::Battlefield);
        play_land(game, actor, "Mountain");
        settle(game);
        assert_eq!(game.state.players[p.index()].life, 20);
        assert_eq!(game.state.players[q.index()].life, 20 - expected);
        assert_eq!(
            game.state.players[q.index()].damage_received_this_turn,
            u128::try_from(expected).unwrap()
        );
    }
}

#[test]
fn the_retreats_choose_their_printed_landfall_modes_and_targets() {
    let p = Player::P1;
    let q = p.other();
    for (name, plus, hagra) in [
        ("Retreat to Hagra", 1, true),
        ("Retreat to Valakut", 2, false),
    ] {
        let mut root = scenario(p);
        put(&mut root, p, name, Zone::Battlefield);
        let attacker = put(&mut root, p, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut root, q, "Grizzly Bears", Zone::Battlefield);
        play_land(&mut root, p, "Mountain");

        let mut pump = root.clone();
        act(&mut pump, Action::ChooseMode { mode: 0 });
        aim(&mut pump, Target::Card(attacker));
        settle(&mut pump);
        assert_eq!(stats(&pump, attacker), (2 + plus, 2));
        assert_eq!(
            pump.keywords(attacker).contains(Keywords::DEATHTOUCH),
            hagra
        );

        act(&mut root, Action::ChooseMode { mode: 1 });
        if !hagra {
            aim(&mut root, Target::Card(enemy));
        }
        settle(&mut root);
        if hagra {
            assert_eq!(root.state.players[p.index()].life, 21);
            assert_eq!(root.state.players[q.index()].life, 19);
        } else {
            root.begin_step(Step::BeginCombat);
            root.prepare_triggers();
            passes(&mut root);
            act(&mut root, Action::Attack { card: attacker });
            act(&mut root, Action::FinishAttackers);
            passes(&mut root);
            reject(
                &mut root,
                Action::Block {
                    blocker: enemy,
                    attacker,
                },
            );
        }
    }
}

#[test]
fn black_and_red_awaken_spells_keep_their_ordinary_effects_and_printed_land_counts() {
    let p = Player::P0;
    let q = p.other();
    for (name, pay_colors, count) in [
        ("Mire's Malice", [0, 0, 1, 0, 0, 5], 3),
        ("Rising Miasma", [0, 0, 2, 0, 0, 5], 3),
        ("Ruinous Path", [0, 0, 2, 0, 0, 5], 4),
        ("Boiling Earth", [0, 0, 0, 1, 0, 6], 4),
    ] {
        let mut root = scenario(p);
        let spell = put(&mut root, p, name, Zone::Hand);
        let land = put(&mut root, p, "Swamp", Zone::Battlefield);
        let enemy_land = put(&mut root, q, "Mountain", Zone::Battlefield);
        let own = put(&mut root, p, "Hill Giant", Zone::Battlefield);
        let enemy = put(&mut root, q, "Hill Giant", Zone::Battlefield);
        let discard = put(&mut root, q, "Island", Zone::Hand);
        let ordinary_target = match name {
            "Mire's Malice" => Some(Target::Player(q)),
            "Ruinous Path" => Some(Target::Card(enemy)),
            _ => None,
        };
        let mut ordinary = root.clone();
        cast(&mut ordinary, spell, ordinary_target);
        let spec = ordinary.object_view(spell).card.awaken().unwrap();
        for awakened in [false, true] {
            let mut game = if awakened {
                root.clone()
            } else {
                ordinary.clone()
            };
            if awakened {
                let object = game.object_ref(spell);
                act(
                    &mut game,
                    Action::AnnouncePrintedManaAlternative {
                        object,
                        face: CastFace::Normal,
                        cost: spec.mana,
                        flash_surcharge: false,
                        origin: PaidCastOrigin::Ordinary,
                    },
                );
                if let Some(target) = ordinary_target {
                    aim(&mut game, target);
                }
                reject(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Card(enemy_land),
                    },
                );
                aim(&mut game, Target::Card(land));
                act(
                    &mut game,
                    Action::PayCosts {
                        payment: pay_colors,
                    },
                );
            }
            passes(&mut game);
            if game
                .legal_actions()
                .contains(&Action::Discard { card: discard })
            {
                act(&mut game, Action::Discard { card: discard });
            }
            settle(&mut game);
            assert!(game.current_kinds(land) & LAND_KIND != 0, "{name}");
            assert_eq!(game.is_creature(land), awakened, "{name}");
            assert_eq!(
                game.counter_count(land, CounterKind::PlusOne),
                if awakened { count } else { 0 },
                "{name}"
            );
            if awakened {
                assert!(game.keywords(land).contains(Keywords::HASTE), "{name}");
                assert!(game.has_subtype(land, "Elemental"), "{name}");
                assert_eq!(
                    stats(&game, land),
                    (i128::from(count), i128::from(count)),
                    "{name}"
                );
            }
            match name {
                "Mire's Malice" => assert_eq!(game.object_view(discard).zone, Zone::Graveyard),
                "Rising Miasma" => {
                    assert_eq!(stats(&game, own), (1, 1));
                    assert_eq!(stats(&game, enemy), (1, 1));
                }
                "Ruinous Path" => assert_eq!(game.object_view(enemy).zone, Zone::Graveyard),
                "Boiling Earth" => {
                    assert_eq!(game.object_view(own).damage, 0);
                    assert_eq!(game.object_view(enemy).damage, 1);
                }
                _ => unreachable!(),
            }
        }
    }
}

#[test]
fn a_copied_firebird_trigger_does_not_return_it_from_another_players_graveyard() {
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let bird = put(&mut game, p, "Akoum Firebird", Zone::Graveyard);
    let original_bird = game.object_ref(bird);
    let favor = put(&mut game, q, "Return the Favor", Zone::Hand);
    play_land(&mut game, p, "Mountain");
    let original_trigger = game.state.stack.last().unwrap().id;
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: favor });
    act(&mut game, Action::ChooseMode { mode: 0 });
    aim(&mut game, Target::Stack(original_trigger));
    pay(&mut game);
    passes(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.controller, q);
    passes(&mut game);
    assert_eq!(game.actor(), Some(q));

    let payment = [0, 0, 0, 2, 0, 4];
    let balance = game.state.players[q.index()].mana;
    let expected = std::array::from_fn(|i| balance[i] - payment[i]);
    act(&mut game, Action::PayResolutionMana { payment });
    assert_eq!(game.state.players[q.index()].mana, expected);
    assert_eq!(game.object_ref(bird), original_bird);
    assert_eq!(game.object_view(bird).zone, Zone::Graveyard);

    assert_eq!(game.state.stack.last().unwrap().id, original_trigger);
    passes(&mut game);
    assert_eq!(game.actor(), Some(p));
    act(&mut game, Action::PayResolutionMana { payment });
    settle(&mut game);
    assert_eq!(game.object_view(bird).zone, Zone::Battlefield);
    assert_eq!(game.object_view(bird).controller, p);
    assert_ne!(game.object_ref(bird), original_bird);
}

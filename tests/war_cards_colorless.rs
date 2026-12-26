use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn use_colorless(game: &mut Game, source: CardId) {
    choose(game, |action| {
        matches!(action, Action::ActivateMana {
        card, production: [0, 0, 0, 0, 0, 1], ..
    } if *card == source)
    });
}

fn activate(game: &mut Game, card: CardId, ability: u16, targets: &[Target]) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    for &target in targets {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn emergence_zone_pays_with_the_exact_land_and_grants_creature_timing_until_cleanup() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player.other());
        let land = put(&mut game, player, "Emergence Zone", Zone::Battlefield);
        let early = put(&mut game, player, "Bear Cub", Zone::Hand);
        let later = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        act(&mut game, Action::Pass);
        let mut mana = game.clone();
        use_colorless(&mut mana, land);
        assert!(mana.object_view(land).tapped);
        assert_eq!(mana.state.players[player.index()].mana[5], 9);
        reject(&mut game, Action::AnnounceCast { card: early });
        activate(&mut game, land, 1, &[]);
        assert_eq!(game.object_view(land).zone, Zone::Graveyard);
        settle(&mut game);
        if game.actor() != Some(player) {
            act(&mut game, Action::Pass);
        }
        cast(&mut game, early, None);
        settle(&mut game);
        assert!(game.on_battlefield(early));
        game.finish_cleanup();
        assert!(
            game.observe(player).players[player.index()]
                .turn_cast_grants
                .is_none_or(|grants| grants.flash_until_cleanup == 0)
        );
        assert_eq!(game.object_view(later).zone, Zone::Hand);
    }
}

#[test]
fn gateway_plaza_chooses_between_its_generic_payment_and_an_exact_sacrifice() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let plaza = put(&mut game, player, "Gateway Plaza", Zone::Hand);
        act(&mut game, Action::PlayLand { card: plaza });
        assert!(game.object_view(plaza).tapped);
        pass_pair(&mut game);
        assert_eq!(
            game.observe(player)
                .resolution_payment
                .unwrap()
                .cost
                .generic,
            1
        );
        let mut decline = game.clone();
        act(&mut decline, Action::DeclineResolutionMana);
        settle(&mut decline);
        assert_eq!(decline.object_view(plaza).zone, Zone::Graveyard);

        act(
            &mut game,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 0, 0, 1],
            },
        );
        settle(&mut game);
        assert!(game.on_battlefield(plaza));
        assert!(game.object_view(plaza).tapped);
        game.state.objects[plaza as usize].tapped = false;
        let choices: Vec<_> = game
            .legal_actions()
            .into_iter()
            .filter_map(|action| match action {
                Action::ActivateMana {
                    card, production, ..
                } if card == plaza => Some(production),
                _ => None,
            })
            .collect();
        assert_eq!(choices.len(), 5);
        assert!(
            choices
                .iter()
                .all(|mana| mana[..5].iter().sum::<u32>() == 1 && mana[5] == 0)
        );
    }
}

fn pair_productions(game: &Game, source: CardId) -> Vec<Mana> {
    let mut pairs: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::ActivateMana {
                card, production, ..
            } if card == source && production != [0; 6] => Some(production),
            _ => None,
        })
        .collect();
    pairs.sort_unstable();
    pairs.dedup();
    pairs
}

#[test]
fn vessel_and_globe_produce_each_unordered_pair_with_their_printed_entry_and_cost() {
    for player in [Player::P0, Player::P1] {
        for (name, initially_tapped) in [("Firemind Vessel", true), ("Guild Globe", false)] {
            let mut game = scenario(player);
            let source = put(&mut game, player, name, Zone::Hand);
            let sampled = put(&mut game, player, "Forest", Zone::Library);
            cast(&mut game, source, None);
            settle(&mut game);
            assert_eq!(game.object_view(source).tapped, initially_tapped);
            assert_eq!(
                game.object_view(sampled).zone,
                if initially_tapped {
                    Zone::Library
                } else {
                    Zone::Hand
                }
            );
            if initially_tapped {
                assert!(pair_productions(&game, source).is_empty());
                game.state.objects[source as usize].tapped = false;
            }
            if !initially_tapped {
                let mut poor = game.clone();
                poor.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
                assert!(pair_productions(&poor, source).is_empty());
            }
            game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
            let pairs = pair_productions(&game, source);
            assert_eq!(pairs.len(), 10);
            assert!(pairs.iter().all(|pair| pair[5] == 0
                && pair.iter().all(|&quantity| quantity <= 1)
                && pair.iter().sum::<u32>() == 2));
            choose(&mut game, |action| {
                matches!(action,
                    Action::ActivateMana { card, production, .. }
                        if *card == source && *production == [1, 1, 0, 0, 0, 0]
                )
            });
            let expected = if initially_tapped {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            };
            assert_eq!(game.object_view(source).zone, expected);
            assert!(game.state.stack.is_empty());
        }
    }
}

#[test]
fn interplanar_beacon_spends_both_restricted_colors_on_a_walker_and_gains_life_on_cast() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let beacon = put(&mut game, player, "Interplanar Beacon", Zone::Battlefield);
        let ordinary = put(&mut game, player, "Iron Bully", Zone::Hand);
        let walker = put(&mut game, player, "Karn, the Great Creator", Zone::Hand);
        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 3];
        let mut colorless = game.clone();
        use_colorless(&mut colorless, beacon);
        assert_eq!(colorless.state.players[player.index()].mana[5], 4);
        assert_eq!(
            pair_productions(&game, beacon)
                .iter()
                .filter(|mana| mana[5] == 0)
                .count(),
            10
        );
        choose(&mut game, |action| {
            matches!(action,
                Action::ActivateMana { card, production, .. }
                    if *card == beacon && *production == [1, 1, 0, 0, 0, 0]
            )
        });
        reject(&mut game, Action::AnnounceCast { card: ordinary });
        cast(&mut game, walker, None);
        assert!(
            game.state
                .stack
                .iter()
                .any(|item| matches!(item.kind, StackKind::TriggeredAbility { .. }))
        );
        settle(&mut game);
        assert_eq!(game.observe(player).players[player.index()].life, 21);
        assert!(game.on_battlefield(walker));
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    }
}

#[test]
fn iron_bully_requires_one_creature_and_can_counter_itself_or_an_opponent() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let artifact = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
        let bully = put(&mut game, player, "Iron Bully", Zone::Hand);
        cast(&mut game, bully, None);
        pass_pair(&mut game);
        assert!(game.on_battlefield(bully));
        assert!(game.keywords(bully).contains(Keywords::MENACE));
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(artifact),
            },
        );
        let mut other = game.clone();
        act(
            &mut other,
            Action::ChooseTarget {
                target: Target::Card(enemy),
            },
        );
        settle(&mut other);
        assert_eq!(other.counter_count(enemy, CounterKind::PlusOne), 1);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(bully),
            },
        );
        settle(&mut game);
        assert_eq!(stats(&game, bully), (2, 2));
    }
}

#[test]
fn statue_taxes_an_opponents_creature_and_causes_life_loss_only_on_its_controllers_end_step() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player.other());
        let statue = put(&mut game, player, "God-Pharaoh's Statue", Zone::Battlefield);
        assert!(game.object_view(statue).is_legendary());
        let creature = put(&mut game, player.other(), "Bear Cub", Zone::Hand);
        game.state.players[player.other().index()].mana = [0, 0, 0, 0, 1, 2];
        reject(&mut game, Action::AnnounceCast { card: creature });
        game.state.players[player.other().index()].mana[5] += 1;
        cast(&mut game, creature, None);
        settle(&mut game);
        assert_eq!(game.state.players[player.other().index()].mana, [0; 6]);

        game.begin_step(Step::End);
        game.give_priority();
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(
            game.observe(player).players[player.other().index()].life,
            20
        );
        game.finish_cleanup();
        assert_eq!(game.state.active, player);
        game.begin_step(Step::End);
        game.give_priority();
        game.prepare_triggers();
        settle(&mut game);
        let victim = &game.observe(player).players[player.other().index()];
        assert_eq!(victim.life, 19);
        assert_eq!(victim.damage_received_this_turn, 0);
    }
}

#[test]
fn bastion_proliferates_a_player_and_every_existing_kind_on_the_selected_permanent() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let bastion = put(&mut game, player, "Karn's Bastion", Zone::Battlefield);
        let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let exact = game.object_ref(creature);
        game.add_counter(creature, CounterKind::PlusOne, 2);
        game.add_counter(creature, CounterKind::Shield, 1);
        game.state.players[player.other().index()].poison_counters = 2;
        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 4];
        activate(&mut game, bastion, 1, &[]);
        assert!(game.object_view(bastion).tapped);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        pass_pair(&mut game);
        act(&mut game, Action::ProliferatePermanent { object: exact });
        act(
            &mut game,
            Action::ProliferatePlayer {
                player: player.other(),
            },
        );
        act(&mut game, Action::FinishProliferate);
        settle(&mut game);
        assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 3);
        assert_eq!(game.counter_count(creature, CounterKind::Shield), 2);
        assert_eq!(
            game.observe(player).players[player.other().index()].poison_counters,
            3
        );
    }
}

#[test]
fn karn_blocks_opposing_artifact_abilities_animates_a_noncreature_and_recovers_owned_exile() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let karn = put(&mut game, player, "Karn, the Great Creator", Zone::Hand);
        let friendly = put(&mut game, player, "Candy Trail", Zone::Battlefield);
        let hostile = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
        let old_exile = put(&mut game, player, "Karn's Bastion", Zone::Exile);
        let artifact = put(&mut game, player, "Firemind Vessel", Zone::Exile);
        cast(&mut game, karn, None);
        settle(&mut game);
        assert_eq!(game.counter_count(karn, CounterKind::Loyalty), 5);

        let mut opposing = game.clone();
        act(&mut opposing, Action::Pass);
        reject(
            &mut opposing,
            Action::AnnounceActivate {
                card: hostile,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        opposing.move_object(karn, Zone::Graveyard);
        activate(&mut opposing, hostile, 0, &[]);
        settle(&mut opposing);

        let mut animated = game.clone();
        activate(&mut animated, karn, 0, &[Target::Card(friendly)]);
        settle(&mut animated);
        assert_eq!(animated.current_kinds(friendly) & 17, 17);
        assert_eq!(stats(&animated, friendly), (1, 1));
        assert_eq!(animated.counter_count(karn, CounterKind::Loyalty), 6);

        activate(&mut game, karn, 1, &[]);
        pass_pair(&mut game);
        reject(&mut game, Action::ChooseSearch { card: old_exile });
        act(&mut game, Action::ChooseSearch { card: artifact });
        act(&mut game, Action::FinishSearch);
        settle(&mut game);
        assert_eq!(game.object_view(artifact).zone, Zone::Hand);
        assert_eq!(game.counter_count(karn, CounterKind::Loyalty), 3);
    }
}

#[test]
fn mana_geode_can_bottom_its_private_scry_and_tap_for_any_color() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let top = put(&mut game, player, "Shock", Zone::Library);
        let geode = put(&mut game, player, "Mana Geode", Zone::Hand);
        cast(&mut game, geode, None);
        pass_pair(&mut game);
        pass_pair(&mut game);
        let bottom = Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        };
        assert!(game.legal_actions().contains(&bottom));
        assert!(!game.observe(player.other()).actions.contains(&bottom));
        act(&mut game, bottom);
        settle(&mut game);
        assert_ne!(game.top_library_card(player), Some(top));
        assert_eq!(pair_productions(&game, geode).len(), 5);
    }
}

#[test]
fn district_counts_live_legendary_types_and_remains_a_land_while_animated() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let district = put(&mut game, player, "Mobilized District", Zone::Battlefield);
        put(&mut game, player, "Lyra Dawnbringer", Zone::Battlefield);
        let walker = put(
            &mut game,
            player,
            "Karn, the Great Creator",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 5);
        put(&mut game, player, "God-Pharaoh's Statue", Zone::Battlefield);
        let action = Action::AnnounceActivate {
            card: district,
            ability: 1,
            counter_payment: Counters::default(),
        };
        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
        // The land may tap to fund itself. A tapped branch can only spend the pool.
        let mut tapped = game.clone();
        use_colorless(&mut tapped, district);
        tapped.state.players[player.index()].mana[5] = 1;
        reject(&mut tapped, action);
        game.state.players[player.index()].mana[5] = 2;
        activate(&mut game, district, 1, &[]);
        settle(&mut game);
        assert_eq!(game.current_kinds(district) & 3, 3);
        assert!(game.has_subtype(district, "Citizen"));
        assert!(game.keywords(district).contains(Keywords::VIGILANCE));
        assert_eq!(stats(&game, district), (3, 3));
        game.finish_cleanup();
        assert_eq!(game.current_kinds(district) & 3, 2);
    }
}

#[test]
fn silverwing_looks_privately_at_the_exact_opposing_top_card() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let top = put(&mut game, player.other(), "Shock", Zone::Library);
        let bird = put(&mut game, player, "Saheeli's Silverwing", Zone::Hand);
        cast(&mut game, bird, None);
        pass_pair(&mut game);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player.other()),
            },
        );
        settle(&mut game);
        assert!(game.keywords(bird).contains(Keywords::FLYING));
        assert_eq!(stats(&game, bird), (2, 3));
        let entitled = game.observe(player).known_library_top[player.other().index()].unwrap();
        assert_eq!(entitled.card, Card::from_name("Shock").unwrap());
        assert_eq!(entitled.object, RevealedLibraryCard::FACE_ONLY);
        assert!(game.observe(player.other()).known_library_top[player.other().index()].is_none());
        game.move_object(top, Zone::Graveyard);
        assert!(game.observe(player).known_library_top[player.other().index()].is_none());
    }
}

#[test]
fn conjurant_prevents_the_full_damage_event_and_removes_only_its_available_counters() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Ugin's Conjurant", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: source });
        act(&mut game, Action::ChooseX { value: 3 });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, source), (3, 3));
        let dealer = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        // Keep a zero-counter Conjurant on the battlefield for inspection.
        game.state.objects[source as usize].growth = Stats {
            power: 0,
            toughness: 6,
        };
        let event = DamageEvent {
            source: game.damage_source(dealer),
            target: Target::Card(source),
            amount: 4,
            combat: false,
            preventable: true,
        };
        let mut unavoidable = game.clone();
        unavoidable.apply_damage_batch(&[DamageEvent {
            preventable: false,
            ..event
        }]);
        unavoidable.advance_replacements(false);
        assert_eq!(unavoidable.object_view(source).damage, 4);
        assert_eq!(unavoidable.counter_count(source, CounterKind::PlusOne), 0);

        game.apply_damage_batch(&[event]);
        game.advance_replacements(false);
        assert_eq!(game.counter_count(source, CounterKind::PlusOne), 0);
        assert_eq!(game.object_view(source).damage, 0);
        assert_eq!(stats(&game, source), (0, 6));
    }
}

#[test]
fn ugin_discounts_its_controllers_colorless_spells_and_returns_the_spirits_exact_private_card() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let ugin = put(&mut game, player, "Ugin, the Ineffable", Zone::Hand);
        let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let colorless_enemy = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
        let top = put(&mut game, player, "Island", Zone::Library);
        cast(&mut game, ugin, None);
        settle(&mut game);
        assert_eq!(game.counter_count(ugin, CounterKind::Loyalty), 4);

        let mut destroy = game.clone();
        act(
            &mut destroy,
            Action::AnnounceActivate {
                card: ugin,
                ability: 1,
                counter_payment: Counters::default(),
            },
        );
        reject(
            &mut destroy,
            Action::ChooseTarget {
                target: Target::Card(colorless_enemy),
            },
        );
        act(
            &mut destroy,
            Action::ChooseTarget {
                target: Target::Card(enemy),
            },
        );
        if matches!(destroy.state.pending, Pending::PayCosts { .. }) {
            pay(&mut destroy);
        }
        settle(&mut destroy);
        assert_eq!(destroy.object_view(enemy).zone, Zone::Graveyard);
        assert_eq!(destroy.counter_count(ugin, CounterKind::Loyalty), 1);

        game.state.players[player.index()].mana = [0; 6];
        let cheap = put(&mut game, player, "Goldvein Pick", Zone::Hand);
        let ordinary = put(&mut game, player, "Bear Cub", Zone::Hand);
        reject(&mut game, Action::AnnounceCast { card: ordinary });
        cast(&mut game, cheap, None);
        settle(&mut game);
        assert!(game.on_battlefield(cheap));

        activate(&mut game, ugin, 0, &[]);
        settle(&mut game);
        let own = game.observe(player);
        let spirit = own
            .objects
            .iter()
            .find(|object| {
                object.zone == Zone::Battlefield && object.card == Card::from_catalogue_id(11154)
            })
            .unwrap();
        assert_eq!(stats(&game, spirit.id), (2, 2));
        assert!(spirit.is_token() && spirit.has_subtype("Spirit") && spirit.colors == 0);
        let exact = game.object_ref(top);
        assert_eq!(
            own.delayed_target_events.unwrap()[0]
                .packet
                .return_link
                .as_ref()
                .unwrap()
                .object,
            exact
        );
        assert!(
            game.observe(player.other()).delayed_target_events.unwrap()[0]
                .packet
                .return_link
                .is_none()
        );
        game.move_object(ugin, Zone::Graveyard);
        game.move_object(spirit.id, Zone::Graveyard);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.object_view(top).zone, Zone::Hand);
    }
}

#[test]
fn war_land_and_artifact_reprints_keep_their_exact_mana_and_charge_behavior() {
    for player in [Player::P0, Player::P1] {
        for (name, color) in [
            ("Plains", ChoiceColor::White),
            ("Island", ChoiceColor::Blue),
            ("Swamp", ChoiceColor::Black),
            ("Mountain", ChoiceColor::Red),
            ("Forest", ChoiceColor::Green),
        ] {
            let mut game = scenario(player);
            let land = put(&mut game, player, name, Zone::Hand);
            act(&mut game, Action::PlayLand { card: land });
            act(&mut game, Action::TapMana { card: land });
            assert!(game.object_view(land).tapped);
            assert_eq!(game.state.players[player.index()].mana[color.index()], 9);
        }
        for (name, a, b) in [
            ("Orzhov Guildgate", ChoiceColor::White, ChoiceColor::Black),
            ("Simic Guildgate", ChoiceColor::Blue, ChoiceColor::Green),
        ] {
            let mut game = scenario(player);
            let land = put(&mut game, player, name, Zone::Hand);
            act(&mut game, Action::PlayLand { card: land });
            assert!(game.object_view(land).tapped);
            assert!(game.has_subtype(land, "Gate"));
            game.state.objects[land as usize].tapped = false;
            let wanted: Vec<_> = [a, b]
                .into_iter()
                .map(|color| {
                    let mut mana = [0; 6];
                    mana[color.index()] = 1;
                    mana
                })
                .collect();
            let offered = pair_productions(&game, land);
            assert_eq!(offered.len(), 2);
            assert!(wanted.iter().all(|mana| offered.contains(mana)));
        }

        let mut game = scenario(player);
        let prismite = put(&mut game, player, "Prismite", Zone::Hand);
        cast(&mut game, prismite, None);
        settle(&mut game);
        assert_eq!(stats(&game, prismite), (2, 1));
        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 4];
        for mana in [[1, 0, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0]] {
            choose(&mut game, |action| {
                matches!(action, Action::ActivateMana { card, production, .. }
                if *card == prismite && *production == mana)
            });
            assert!(!game.object_view(prismite).tapped);
        }
        assert_eq!(game.state.players[player.index()].mana, [1, 1, 0, 0, 0, 0]);

        let mut game = scenario(player);
        let blast_zone = put(&mut game, player, "Blast Zone", Zone::Hand);
        act(&mut game, Action::PlayLand { card: blast_zone });
        assert_eq!(game.counter_count(blast_zone, CounterKind::Charge), 1);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: blast_zone,
                ability: 1,
                counter_payment: Counters::default(),
            },
        );
        act(&mut game, Action::ChooseX { value: 1 });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.counter_count(blast_zone, CounterKind::Charge), 2);
        game.state.objects[blast_zone as usize].tapped = false;
        let swept = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let spared = put(&mut game, player, "Candy Trail", Zone::Battlefield);
        activate(&mut game, blast_zone, 2, &[]);
        assert_eq!(game.object_view(blast_zone).zone, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.object_view(swept).zone, Zone::Graveyard);
        assert!(game.on_battlefield(spared));
    }
}

#[test]
fn war_factories_preserve_their_printed_characteristics_and_exact_granted_effects() {
    let factories = [
        (11154, "Spirit", 0, 2, 2, Keywords::NONE),
        (11155, "Soldier", 1, 2, 2, Keywords::VIGILANCE),
        (11156, "Wall", 1, 0, 3, Keywords::DEFENDER),
        (11157, "Wizard", 2, 2, 2, Keywords::NONE),
        (11158, "Assassin", 4, 1, 1, Keywords::DEATHTOUCH),
        (11159, "Zombie Army", 4, 0, 0, Keywords::NONE),
        (11160, "Zombie Warrior", 4, 4, 4, Keywords::VIGILANCE),
        (11161, "Citizen", 31, 2, 2, Keywords::NONE),
        (11162, "Wolf", 17, 3, 3, Keywords::NONE),
    ];
    for (id, subtypes, colors, power, toughness, keywords) in factories {
        let card = Card::from_catalogue_id(id);
        assert_eq!(card.token_info().unwrap().subtypes, subtypes);
        assert_eq!(card.colors(), colors);
        assert!(matches!(card.effect(), Effect::Creature(p, t) if (p, t) == (power, toughness)));
        assert!(card.keywords().contains(keywords));
    }
    assert!(Card::from_catalogue_id(11162).is_legendary());
    assert!(Card::from_catalogue_id(11163).is_emblem());

    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let factory = Card::from_catalogue_id(11158);
        game.create_tokens(player, factory, 1, false);
        let assassin = game.controlled_token_ids(player).next().unwrap();
        let victim = put(
            &mut game,
            player.other(),
            "Karn, the Great Creator",
            Zone::Battlefield,
        );
        game.add_counter(victim, CounterKind::Loyalty, 5);
        game.apply_damage_batch(&[DamageEvent {
            source: game.damage_source(assassin),
            target: Target::Card(victim),
            amount: 1,
            combat: false,
            preventable: true,
        }]);
        assert_eq!(game.counter_count(victim, CounterKind::Loyalty), 4);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);

        let friendly = put(&mut game, player, "Forest", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Forest", Zone::Battlefield);
        game.create_emblem(player, Card::from_catalogue_id(11163));
        assert!(game.keywords(friendly).contains(Keywords::INDESTRUCTIBLE));
        assert!(!game.keywords(enemy).contains(Keywords::INDESTRUCTIBLE));
        game.destroy_objects_outcome([game.object_ref(friendly), game.object_ref(enemy)]);
        assert!(game.on_battlefield(friendly));
        assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    }
}

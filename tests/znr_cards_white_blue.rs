use rustmage as _;

#[path = "znr_cards_white_blue/blue.rs"]
mod blue;
mod support;
#[path = "znr_cards_white_blue/white_value.rs"]
mod white_value;
mod white_party {
    use crate::support::*;
    use rustmage_core::{cards::*, engine::*};

    fn target(card: CardId) -> Action {
        Action::ChooseTarget {
            target: Target::Card(card),
        }
    }

    fn pass_pair(game: &mut Game) {
        act(game, Action::Pass);
        act(game, Action::Pass);
    }

    fn kicked(game: &mut Game, card: CardId, pay_kicker: bool) {
        act(game, Action::AnnounceCast { card });
        act(game, Action::ChooseKicker { pay: pay_kicker });
        pay(game);
    }

    fn equip(game: &mut Game, item: CardId, creature: CardId) {
        act(
            game,
            Action::AnnounceActivate {
                card: item,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(game, target(creature));
        pay(game);
        settle(game);
    }

    #[test]
    fn allied_assault_uses_distinct_roles_and_allows_zero_or_two_creature_targets() {
        let player = Player::P0;
        let mut game = scenario(player);
        let ally = put(
            &mut game,
            player,
            "Cliffhaven Sell-Sword",
            Zone::Battlefield,
        );
        let ally_view = game.object_view(ally);
        assert!(ally_view.has_subtype("Kor") && ally_view.has_subtype("Warrior"));
        assert_eq!(stats(&game, ally), (3, 1));
        put(&mut game, player, "Beskir Shieldmate", Zone::Battlefield);
        put(
            &mut game,
            player,
            "Priest of Ancient Lore",
            Zone::Battlefield,
        );
        let opponent = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let spell = put(&mut game, player, "Allied Assault", Zone::Hand);

        let mut zero = game.clone();
        announce(&mut zero, spell, &[]);
        settle(&mut zero);
        assert_eq!(stats(&zero, ally), (3, 1));
        assert_eq!(stats(&zero, opponent), (2, 2));

        announce(
            &mut game,
            spell,
            &[Target::Card(ally), Target::Card(opponent)],
        );
        settle(&mut game);
        assert_eq!(stats(&game, ally), (5, 3));
        assert_eq!(stats(&game, opponent), (4, 4));
    }

    #[test]
    fn angelheart_protector_can_save_only_a_controlled_creature() {
        let player = Player::P1;
        let mut game = scenario(player);
        let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let protector = put(&mut game, player, "Angelheart Protector", Zone::Hand);
        cast(&mut game, protector, None);
        pass_pair(&mut game);
        reject(&mut game, target(enemy));
        act(&mut game, target(ally));
        settle(&mut game);
        assert!(
            game.object_view(ally)
                .keywords
                .contains(Keywords::INDESTRUCTIBLE)
        );
        let destroy = put(&mut game, player, "Murder", Zone::Hand);
        cast(&mut game, destroy, Some(Target::Card(ally)));
        settle(&mut game);
        assert_eq!(game.object_view(ally).zone, Zone::Battlefield);
    }

    #[test]
    fn archon_limits_both_casters_and_taps_only_an_opponents_nonbasic_land() {
        let player = Player::P0;
        for opponent_controls_source in [false, true] {
            for land_name in ["Forest", "Evolving Wilds"] {
                let mut game = scenario(player);
                let controller = if opponent_controls_source {
                    player.other()
                } else {
                    player
                };
                let archon = put(&mut game, controller, "Archon of Emeria", Zone::Battlefield);
                assert!(game.object_view(archon).keywords.contains(Keywords::FLYING));
                let land = put(&mut game, player, land_name, Zone::Hand);
                act(&mut game, Action::PlayLand { card: land });
                assert_eq!(
                    game.object_view(land).tapped,
                    opponent_controls_source && land_name == "Evolving Wilds"
                );
                let first = put(&mut game, player, "Shock", Zone::Hand);
                let second = put(&mut game, player, "Shock", Zone::Hand);
                cast(&mut game, first, Some(Target::Player(player.other())));
                settle(&mut game);
                assert_eq!(game.state.players[player.other().index()].life, 18);
                reject(&mut game, Action::AnnounceCast { card: second });
            }
        }
    }

    #[test]
    fn archpriest_and_aspirant_read_party_and_combat_with_distinct_target_rules() {
        let player = Player::P0;
        let mut game = scenario(player);
        let priest = put(&mut game, player, "Archpriest of Iona", Zone::Battlefield);
        put(
            &mut game,
            player,
            "Cliffhaven Sell-Sword",
            Zone::Battlefield,
        );
        let rogue = put(&mut game, player, "Brinebarrow Intruder", Zone::Battlefield);
        let wizard = put(&mut game, player, "Academy Loremaster", Zone::Battlefield);
        let enemy = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        assert_eq!(stats(&game, priest), (4, 2));
        let mut short = game.clone();
        assert!(short.move_object(wizard, Zone::Hand).moved);
        pass_pair(&mut short);
        assert!(!short.legal_actions().contains(&target(enemy)));
        assert_eq!(stats(&short, priest), (3, 2));

        pass_pair(&mut game);
        act(&mut game, target(enemy));
        let mut lost_role = game.clone();
        assert!(lost_role.move_object(rogue, Zone::Hand).moved);
        settle(&mut lost_role);
        assert_eq!(stats(&lost_role, enemy), (2, 2));
        settle(&mut game);
        assert_eq!(stats(&game, enemy), (3, 3));
        assert!(game.object_view(enemy).keywords.contains(Keywords::FLYING));

        let mut game = scenario(player);
        let aspirant = put(&mut game, player, "Luminarch Aspirant", Zone::Battlefield);
        let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        pass_pair(&mut game);
        reject(&mut game, target(enemy));
        act(&mut game, target(ally));
        settle(&mut game);
        assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
        assert_eq!(game.counter_count(aspirant, CounterKind::PlusOne), 0);
    }

    #[test]
    fn landfall_boosts_jerboas_team_grows_fledgling_or_taps_an_opposing_creature() {
        let player = Player::P0;
        for (name, initial_self, expected_self) in [
            ("Canyon Jerboa", (1, 2), (2, 3)),
            ("Fearless Fledgling", (1, 1), (2, 2)),
            ("Makindi Ox", (4, 4), (4, 4)),
        ] {
            let mut game = scenario(player);
            let source = put(&mut game, player, name, Zone::Battlefield);
            let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
            let enemy = put(
                &mut game,
                player.other(),
                "Grizzly Bears",
                Zone::Battlefield,
            );
            let forest = put(&mut game, player, "Forest", Zone::Hand);
            let foreign_forest = put(&mut game, player.other(), "Forest", Zone::Hand);
            assert!(game.move_object(foreign_forest, Zone::Battlefield).moved);
            settle(&mut game);
            assert_eq!(stats(&game, source), initial_self);
            act(&mut game, Action::PlayLand { card: forest });
            if name == "Makindi Ox" {
                reject(&mut game, target(ally));
                act(&mut game, target(enemy));
            }
            settle(&mut game);
            assert_eq!(stats(&game, source), expected_self);
            assert_eq!(
                stats(&game, ally),
                if name == "Canyon Jerboa" {
                    (3, 3)
                } else {
                    (2, 2)
                }
            );
            assert_eq!(game.object_view(enemy).tapped, name == "Makindi Ox");
            assert_eq!(
                game.counter_count(source, CounterKind::PlusOne),
                u64::from(name == "Fearless Fledgling")
            );
            assert_eq!(
                game.object_view(source).keywords.contains(Keywords::FLYING),
                name == "Fearless Fledgling"
            );
        }
    }

    #[test]
    fn dauntless_unity_and_kitesail_cleric_only_get_their_paid_kicker_results() {
        let player = Player::P1;
        for paid in [false, true] {
            let mut game = scenario(player);
            let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
            let enemy = put(
                &mut game,
                player.other(),
                "Grizzly Bears",
                Zone::Battlefield,
            );
            let unity = put(&mut game, player, "Dauntless Unity", Zone::Hand);
            kicked(&mut game, unity, paid);
            settle(&mut game);
            assert_eq!(stats(&game, ally), if paid { (4, 3) } else { (3, 3) });
            assert_eq!(stats(&game, enemy), (2, 2));
            let cleric = put(&mut game, player, "Kitesail Cleric", Zone::Hand);
            kicked(&mut game, cleric, paid);
            pass_pair(&mut game);
            if paid {
                let mut zero = game.clone();
                act(&mut zero, Action::FinishTargets);
                settle(&mut zero);
                assert!(!zero.object_view(ally).tapped && !zero.object_view(enemy).tapped);
                act(&mut game, target(ally));
                act(&mut game, target(enemy));
            }
            settle(&mut game);
            assert_eq!(game.object_view(ally).tapped, paid);
            assert_eq!(game.object_view(enemy).tapped, paid);
            assert!(game.object_view(cleric).keywords.contains(Keywords::FLYING));
        }
    }

    #[test]
    fn emeria_captain_and_kabira_outrider_count_their_own_entering_warrior() {
        let player = Player::P0;
        for name in ["Emeria Captain", "Kabira Outrider"] {
            let mut game = scenario(player);
            put(
                &mut game,
                player,
                "Priest of Ancient Lore",
                Zone::Battlefield,
            );
            put(&mut game, player, "Academy Loremaster", Zone::Battlefield);
            let source = put(&mut game, player, name, Zone::Hand);
            let bear = put(
                &mut game,
                player.other(),
                "Grizzly Bears",
                Zone::Battlefield,
            );
            cast(&mut game, source, None);
            if name == "Kabira Outrider" {
                pass_pair(&mut game);
                act(&mut game, target(bear));
            }
            settle(&mut game);
            if name == "Emeria Captain" {
                assert_eq!(game.counter_count(source, CounterKind::PlusOne), 3);
                assert!(
                    game.object_view(source)
                        .keywords
                        .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
                );
            } else {
                assert_eq!(stats(&game, bear), (5, 5));
                assert_eq!(game.counter_count(source, CounterKind::PlusOne), 0);
            }
        }
    }

    #[test]
    fn other_controlled_cleric_gives_live_lifelink_and_celebrant_sees_its_own_entry() {
        let player = Player::P0;
        let mut game = scenario(player);
        let healer = put(&mut game, player, "Expedition Healer", Zone::Battlefield);
        assert!(
            game.object_view(healer)
                .keywords
                .contains(Keywords::VIGILANCE)
        );
        assert!(
            !game
                .object_view(healer)
                .keywords
                .contains(Keywords::LIFELINK)
        );
        put(
            &mut game,
            player.other(),
            "Priest of Ancient Lore",
            Zone::Battlefield,
        );
        assert!(
            !game
                .object_view(healer)
                .keywords
                .contains(Keywords::LIFELINK)
        );
        let celebrant = put(&mut game, player, "Kor Celebrant", Zone::Hand);
        cast(&mut game, celebrant, None);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 21);
        assert!(
            game.object_view(healer)
                .keywords
                .contains(Keywords::LIFELINK)
        );
        let next = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        cast(&mut game, next, None);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 22);
        let foreign = put(&mut game, player.other(), "Grizzly Bears", Zone::Hand);
        assert!(game.move_object(foreign, Zone::Battlefield).moved);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 22);
        let bounce = put(&mut game, player, "Unsummon", Zone::Hand);
        cast(&mut game, bounce, Some(Target::Card(celebrant)));
        settle(&mut game);
        assert!(
            !game
                .object_view(healer)
                .keywords
                .contains(Keywords::LIFELINK)
        );
    }

    #[test]
    fn farsight_adept_draws_one_card_for_each_of_the_two_players() {
        let player = Player::P1;
        let mut game = scenario(player);
        let adept = put(&mut game, player, "Farsight Adept", Zone::Hand);
        let lengths = game.state.players.each_ref().map(|seat| seat.library.len());
        cast(&mut game, adept, None);
        pass_pair(&mut game);
        let pick = Action::ChooseTarget {
            target: Target::Player(player.other()),
        };
        if game.legal_actions().contains(&pick) {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(player),
                },
            );
            act(&mut game, pick);
        }
        settle(&mut game);
        assert_eq!(
            game.state.players.each_ref().map(|seat| seat.library.len()),
            lengths.map(|length| length - 1)
        );
        assert_eq!(stats(&game, adept), (3, 3));
    }

    #[test]
    fn journey_reduces_only_generic_and_holds_an_opponents_nonland_until_departure() {
        let player = Player::P1;
        let mut game = scenario(player);
        let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let enemy_land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
        put(
            &mut game,
            player,
            "Cliffhaven Sell-Sword",
            Zone::Battlefield,
        );
        put(
            &mut game,
            player,
            "Priest of Ancient Lore",
            Zone::Battlefield,
        );
        let journey = put(&mut game, player, "Journey to Oblivion", Zone::Hand);
        game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 1];
        reject(&mut game, Action::AnnounceCast { card: journey });
        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 3];
        reject(&mut game, Action::AnnounceCast { card: journey });
        game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 2];
        cast(&mut game, journey, None);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        pass_pair(&mut game);
        reject(&mut game, target(bear));
        reject(&mut game, target(enemy_land));
        act(&mut game, target(enemy));
        settle(&mut game);
        assert_eq!(game.object_view(enemy).zone, Zone::Exile);
        let enchantment_destroy = put(&mut game, player, "Disenchant", Zone::Hand);
        game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 1];
        cast(&mut game, enchantment_destroy, Some(Target::Card(journey)));
        settle(&mut game);
        assert_eq!(game.object_view(journey).zone, Zone::Graveyard);
        assert_eq!(game.object_view(enemy).zone, Zone::Battlefield);
    }

    #[test]
    fn kabira_takedown_counts_creatures_and_the_back_face_taps_for_white() {
        let player = Player::P0;
        let mut game = scenario(player);
        put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        put(
            &mut game,
            player,
            "Cliffhaven Sell-Sword",
            Zone::Battlefield,
        );
        let enemy = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let modal = put(
            &mut game,
            player,
            "Kabira Takedown // Kabira Plateau",
            Zone::Hand,
        );
        let mut land = game.clone();
        act(&mut land, Action::PlayLandBack { card: modal });
        assert_eq!(land.object_view(modal).name, "Kabira Plateau");
        assert!(land.object_view(modal).tapped);
        let produce_white = |action: &Action| {
            matches!(action, Action::ActivateMana { card, production, .. }
                if *card == modal && *production == [1, 0, 0, 0, 0, 0])
        };
        assert!(!land.legal_actions().iter().any(produce_white));
        land.state.objects[modal as usize].tapped = false;
        land.state.players[player.index()].mana = [0; 6];
        choose(&mut land, produce_white);
        assert_eq!(land.state.players[player.index()].mana, [1, 0, 0, 0, 0, 0]);

        cast(&mut game, modal, Some(Target::Card(enemy)));
        settle(&mut game);
        assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
        assert_eq!(game.object_view(modal).zone, Zone::Graveyard);
    }

    #[test]
    fn kor_blademaster_grants_double_strike_only_to_controlled_equipped_warriors() {
        let player = Player::P0;
        let mut game = scenario(player);
        let master = put(&mut game, player, "Kor Blademaster", Zone::Battlefield);
        let warrior = put(
            &mut game,
            player,
            "Cliffhaven Sell-Sword",
            Zone::Battlefield,
        );
        let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let gear = put(&mut game, player, "Goldvein Pick", Zone::Battlefield);
        assert!(
            game.object_view(master)
                .keywords
                .contains(Keywords::DOUBLE_STRIKE)
        );
        assert!(
            !game
                .object_view(warrior)
                .keywords
                .contains(Keywords::DOUBLE_STRIKE)
        );
        equip(&mut game, gear, warrior);
        assert!(
            game.object_view(warrior)
                .keywords
                .contains(Keywords::DOUBLE_STRIKE)
        );
        equip(&mut game, gear, bear);
        assert!(
            !game
                .object_view(warrior)
                .keywords
                .contains(Keywords::DOUBLE_STRIKE)
        );
        assert!(
            !game
                .object_view(bear)
                .keywords
                .contains(Keywords::DOUBLE_STRIKE)
        );
    }
}

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn effect_choice(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}

fn until(game: &mut Game, goal: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if goal(game) {
            return;
        }
        if game.state.pending == Pending::Damage {
            let range = game.damage_assignment_range().unwrap();
            act(
                game,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        } else {
            choose(game, |action| {
                matches!(
                    action,
                    Action::Pass
                        | Action::PutTrigger { .. }
                        | Action::FinishAttackers
                        | Action::FinishBlockers
                )
            });
        }
    }
    panic!("choice was not reached at {:?}", game.state.step);
}

fn tokens(game: &Game, owner: Player, identity: &str) -> Vec<CardId> {
    game.observe(owner)
        .objects
        .iter()
        .filter(|view| {
            view.zone == Zone::Battlefield
                && view.owner == owner
                && view.is_token()
                && view.card.identity() == identity
        })
        .map(|view| view.id)
        .collect()
}

#[test]
fn angel_of_destiny_remembers_the_declared_attacker_and_restores_actual_damage_as_life() {
    let player = Player::P0;
    for angel_attacks in [false, true] {
        let mut game = scenario(player);
        game.state.players[player.index()].life = if angel_attacks { 31 } else { 33 };
        let angel = put(&mut game, player, "Angel of Destiny", Zone::Battlefield);
        let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        assert!(
            game.object_view(angel)
                .keywords
                .contains(Keywords::FLYING.union(Keywords::DOUBLE_STRIKE))
        );
        until(&mut game, |g| g.state.pending == Pending::Attackers);
        act(
            &mut game,
            Action::Attack {
                card: if angel_attacks { angel } else { bear },
            },
        );
        act(&mut game, Action::FinishAttackers);
        until(&mut game, |g| g.state.step == Step::End);
        assert_eq!(game.state.players[player.index()].life, 35);
        assert_eq!(game.state.players[player.other().index()].life, 20);
        settle(&mut game);
        assert_eq!(game.outcome().is_some(), angel_attacks);
    }
}

#[test]
fn attended_healer_creates_one_cat_and_can_give_an_opposing_cleric_lifelink() {
    let player = Player::P1;
    let mut game = scenario(player);
    let healer = put(&mut game, player, "Attended Healer", Zone::Battlefield);
    let foreign_cleric = put(
        &mut game,
        player.other(),
        "Priest of Ancient Lore",
        Zone::Battlefield,
    );
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    act(&mut game, activate(healer));
    reject(&mut game, target(healer));
    reject(&mut game, target(bear));
    act(&mut game, target(foreign_cleric));
    pay(&mut game);
    settle(&mut game);
    assert!(
        game.object_view(foreign_cleric)
            .keywords
            .contains(Keywords::LIFELINK)
    );
    let cleric = put(
        &mut game,
        player,
        "Skyclave Cleric // Skyclave Basilica",
        Zone::Hand,
    );
    let overseer = put(&mut game, player, "Inspiring Overseer", Zone::Hand);
    cast(&mut game, cleric, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
    cast(&mut game, overseer, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);
    let cats = tokens(&game, player, "@token/znr-cat");
    assert_eq!(cats.len(), 1);
    assert_eq!(stats(&game, cats[0]), (1, 1));
    assert!(game.object_view(cats[0]).has_subtype("Cat"));
}

#[test]
fn emeria_creates_flying_angels_and_protects_its_existing_nonangels() {
    let player = Player::P1;
    let mut game = scenario(player);
    let spell = put(
        &mut game,
        player,
        "Emeria's Call // Emeria, Shattered Skyclave",
        Zone::Hand,
    );
    let own_nonangel = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let own_angel = put(&mut game, player, "Serra Angel", Zone::Battlefield);
    let foreign = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    cast(&mut game, spell, None);
    settle(&mut game);
    let angels = tokens(&game, player, "@token/znr-angel-warrior");
    assert_eq!(angels.len(), 2);
    for token in angels {
        assert_eq!(stats(&game, token), (4, 4));
        assert!(game.object_view(token).has_subtype("Warrior"));
        assert!(game.object_view(token).keywords.contains(Keywords::FLYING));
        assert!(
            !game
                .object_view(token)
                .keywords
                .contains(Keywords::INDESTRUCTIBLE)
        );
    }
    assert!(
        game.object_view(own_nonangel)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    let late = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    for id in [own_angel, foreign, late] {
        assert!(
            !game
                .object_view(id)
                .keywords
                .contains(Keywords::INDESTRUCTIBLE)
        );
    }
}

#[test]
fn white_modal_backs_play_as_lands_and_their_printed_abilities_produce_white() {
    let player = Player::P0;
    for (physical, back, pay_life) in [
        (
            "Emeria's Call // Emeria, Shattered Skyclave",
            "Emeria, Shattered Skyclave",
            true,
        ),
        ("Makindi Stampede // Makindi Mesas", "Makindi Mesas", false),
        ("Ondu Inversion // Ondu Skyruins", "Ondu Skyruins", false),
        ("Sejiri Shelter // Sejiri Glacier", "Sejiri Glacier", false),
        (
            "Skyclave Cleric // Skyclave Basilica",
            "Skyclave Basilica",
            false,
        ),
    ] {
        let mut game = scenario(player);
        let card = put(&mut game, player, physical, Zone::Hand);
        act(&mut game, Action::PlayLandBack { card });
        if pay_life {
            let mut decline = game.clone();
            act(&mut decline, Action::ChooseEntryLife { pay: false });
            assert!(decline.object_view(card).tapped);
            assert_eq!(decline.state.players[player.index()].life, 20);
            act(&mut game, Action::ChooseEntryLife { pay: true });
            assert_eq!(game.state.players[player.index()].life, 17);
        }
        let view = game.object_view(card);
        assert_eq!(
            (view.name, view.zone, view.tapped),
            (back, Zone::Battlefield, !pay_life)
        );
        game.state.objects[card as usize].tapped = false;
        game.state.players[player.index()].mana = [0; 6];
        choose(&mut game, |action| {
            matches!(action, Action::ActivateMana { card: land, production, .. }
                if *land == card && *production == [1, 0, 0, 0, 0, 0])
        });
        assert_eq!(
            game.state.players[player.index()].mana,
            [1, 0, 0, 0, 0, 0],
            "{back}"
        );
    }
}

#[test]
fn legion_angels_wish_hides_pool_and_only_reveals_an_owned_copy() {
    let player = Player::P0;
    let angel = Card::from_name("Legion Angel").unwrap();
    let foil = Card::from_name("Serra Angel").unwrap();
    let outside = Game::new_with_outside(
        Config {
            decks: [vec![Card::Forest; 7], vec![Card::Forest; 7]],
            seed: 585,
            starting_player: player,
            deck_rules: DeckRules::Freeform,
        },
        OutsideGameConfig {
            mode: OutsideGameMode::CasualCollection,
            pools: [vec![foil, angel], vec![angel]],
        },
    )
    .unwrap();
    let mut game = scenario(player);
    game.state.outside_game = outside.state.outside_game;
    let source = spawn(&mut game, player, angel, Zone::Hand);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert!(game.object_view(source).keywords.contains(Keywords::FLYING));
    assert!(
        game.observe(player.other())
            .outside_choice
            .unwrap()
            .pool
            .is_none()
    );
    reject(&mut game, Action::ChooseOutsideCard { index: 0 });
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineOutsideCards);
    assert!(decline.observe(player.other()).known_hand.is_empty());
    act(&mut game, Action::ChooseOutsideCard { index: 1 });
    let observer = game.observe(player.other());
    assert_eq!(observer.known_hand.len(), 1);
    let picked = game.object_view(observer.known_hand[0].card);
    assert_eq!(
        (picked.card, picked.owner, picked.zone),
        (angel, player, Zone::Hand)
    );
}

#[test]
fn stampede_banneret_and_felidar_have_separate_group_and_landfall_bonuses() {
    let player = Player::P0;
    let mut game = scenario(player);
    let banneret = put(&mut game, player, "Sea Gate Banneret", Zone::Battlefield);
    let felidar = put(&mut game, player, "Prowling Felidar", Zone::Battlefield);
    let foreign = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let land = put(&mut game, player, "Forest", Zone::Hand);
    let spell = put(
        &mut game,
        player,
        "Makindi Stampede // Makindi Mesas",
        Zone::Hand,
    );
    act(&mut game, Action::PlayLand { card: land });
    settle(&mut game);
    assert_eq!(game.counter_count(felidar, CounterKind::PlusOne), 1);
    assert!(
        game.object_view(felidar)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(stats(&game, felidar), (5, 6));
    assert_eq!(stats(&game, banneret), (3, 4));
    game.state.objects[land as usize].tapped = true;
    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 3];
    reject(&mut game, activate(banneret));
    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 4];
    act(&mut game, activate(banneret));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, felidar), (6, 7));
    assert_eq!(stats(&game, banneret), (4, 5));
    assert_eq!(stats(&game, foreign), (2, 2));
    assert!(!game.object_view(banneret).tapped);
}

#[test]
fn maul_attaches_on_entry_and_resolute_strike_can_move_it_to_a_foreign_warrior() {
    let player = Player::P0;
    let mut game = scenario(player);
    let maul = put(&mut game, player, "Maul of the Skyclaves", Zone::Hand);
    let bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let spare = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(
        &mut game,
        player.other(),
        "Cliffhaven Sell-Sword",
        Zone::Battlefield,
    );
    let foreign_equipment = put(
        &mut game,
        player.other(),
        "Goldvein Pick",
        Zone::Battlefield,
    );
    cast(&mut game, maul, None);
    pass_pair(&mut game);
    reject(&mut game, target(foreign));
    act(&mut game, target(bearer));
    settle(&mut game);
    assert_eq!(stats(&game, bearer), (4, 4));
    assert!(
        game.object_view(bearer)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::FIRST_STRIKE))
    );
    let strike = put(&mut game, player, "Resolute Strike", Zone::Hand);
    let mut non_warrior = game.clone();
    cast(&mut non_warrior, strike, Some(Target::Card(spare)));
    settle(&mut non_warrior);
    assert_eq!(stats(&non_warrior, spare), (4, 4));
    assert_eq!(
        non_warrior.object_view(maul).attached_to,
        Some(non_warrior.object_ref(bearer))
    );

    cast(&mut game, strike, Some(Target::Card(foreign)));
    pass_pair(&mut game);
    let wrong = Action::ChooseEquipmentAttachment {
        equipment: Some(game.object_ref(foreign_equipment)),
    };
    reject(&mut game, wrong);
    let right = Action::ChooseEquipmentAttachment {
        equipment: Some(game.object_ref(maul)),
    };
    act(&mut game, right);
    settle(&mut game);
    assert_eq!(stats(&game, foreign), (7, 5));
    assert_eq!(stats(&game, bearer), (2, 2));

    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 3];
    reject(&mut game, activate(maul));
    game.state.players[player.index()].mana = [2, 0, 0, 0, 0, 2];
    act(&mut game, activate(maul));
    act(&mut game, target(spare));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, foreign), (5, 3));
    assert_eq!(stats(&game, spare), (4, 4));
}

#[test]
fn binding_disables_mana_and_loyalty_actions_while_lynx_recounts_its_controller_turn() {
    let player = Player::P0;
    let mut game = scenario(player);
    let own_lynx = put(&mut game, player, "Mesa Lynx", Zone::Battlefield);
    let foreign_lynx = put(&mut game, player.other(), "Mesa Lynx", Zone::Battlefield);
    assert_eq!(stats(&game, own_lynx), (2, 1));
    assert_eq!(stats(&game, foreign_lynx), (2, 3));
    game.record_control(game.object_ref(foreign_lynx), player, None);
    assert_eq!(stats(&game, foreign_lynx), (2, 1));

    for name in ["Llanowar Elves", "Liliana, Dreadhorde General"] {
        let mut game = game.clone();
        let subject = put(&mut game, player, name, Zone::Battlefield);
        if name.contains("Liliana") {
            game.add_counter(subject, CounterKind::Loyalty, 6);
        }
        let binding = put(&mut game, player, "Nahiri's Binding", Zone::Hand);
        let plain_artifact = put(
            &mut game,
            player.other(),
            "Goldvein Pick",
            Zone::Battlefield,
        );
        if name.contains("Liliana") {
            assert!(game.legal_actions().contains(&activate(subject)));
        } else {
            assert!(
                game.legal_actions()
                    .contains(&Action::TapMana { card: subject })
            );
        }
        act(&mut game, Action::AnnounceCast { card: binding });
        reject(&mut game, target(plain_artifact));
        act(&mut game, target(subject));
        pay(&mut game);
        settle(&mut game);
        assert_eq!(
            game.object_view(binding).attached_to,
            Some(game.object_ref(subject))
        );
        reject(&mut game, activate(subject));
        if name == "Llanowar Elves" {
            reject(&mut game, Action::TapMana { card: subject });
            assert!(game.combat_restricted(subject, true));
            assert!(game.combat_restricted(subject, false));
            until(&mut game, |g| g.state.pending == Pending::Attackers);
            reject(&mut game, Action::Attack { card: subject });
        }
    }
}

#[test]
fn ondu_inversion_destroys_only_nonlands_and_smite_checks_live_power() {
    let player = Player::P1;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let gear = put(
        &mut game,
        player.other(),
        "Goldvein Pick",
        Zone::Battlefield,
    );
    let large = put(&mut game, player.other(), "Serra Angel", Zone::Battlefield);
    let small = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let smite = put(&mut game, player, "Smite the Monstrous", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: smite });
    reject(&mut game, target(small));
    act(&mut game, target(large));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(large).zone, Zone::Graveyard);
    let inversion = put(
        &mut game,
        player,
        "Ondu Inversion // Ondu Skyruins",
        Zone::Hand,
    );
    cast(&mut game, inversion, None);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert_eq!(game.object_view(gear).zone, Zone::Graveyard);
    assert_eq!(game.object_view(small).zone, Zone::Graveyard);
}

#[test]
fn tactics_and_tactician_distinguish_a_declared_warrior_and_a_benched_creature() {
    let player = Player::P0;
    for companion_attacks in [false, true] {
        let mut game = scenario(player);
        let tactician = put(&mut game, player, "Paired Tactician", Zone::Battlefield);
        let companion = put(
            &mut game,
            player,
            "Cliffhaven Sell-Sword",
            Zone::Battlefield,
        );
        let cleric = put(
            &mut game,
            player,
            "Priest of Ancient Lore",
            Zone::Battlefield,
        );
        let tactics = put(&mut game, player, "Practiced Tactics", Zone::Hand);
        until(&mut game, |g| g.state.pending == Pending::Attackers);
        act(&mut game, Action::Attack { card: tactician });
        if companion_attacks {
            act(&mut game, Action::Attack { card: companion });
        }
        act(&mut game, Action::FinishAttackers);
        settle(&mut game);
        assert_eq!(
            game.counter_count(tactician, CounterKind::PlusOne),
            u64::from(companion_attacks)
        );
        game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 0];
        act(&mut game, Action::AnnounceCast { card: tactics });
        reject(&mut game, target(cleric));
        act(&mut game, target(tactician));
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(tactician).zone, Zone::Graveyard);
        assert_eq!(game.object_view(companion).zone, Zone::Battlefield);
    }
}

#[test]
fn pressure_point_taps_and_draws_while_sejiri_can_make_its_target_illegal() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let pressure = put(&mut game, player, "Pressure Point", Zone::Hand);
    let shelter = put(
        &mut game,
        player,
        "Sejiri Shelter // Sejiri Glacier",
        Zone::Hand,
    );
    let initial = game.state.players[player.index()].library.len();
    let mut direct = game.clone();
    cast(&mut direct, pressure, Some(Target::Card(foreign)));
    settle(&mut direct);
    assert!(direct.object_view(foreign).tapped);
    assert_eq!(
        direct.state.players[player.index()].library.len(),
        initial - 1
    );

    cast(&mut game, pressure, Some(Target::Card(bear)));
    act(&mut game, Action::AnnounceCast { card: shelter });
    reject(&mut game, target(foreign));
    act(&mut game, target(bear));
    pay(&mut game);
    pass_pair(&mut game);
    let choice = game.observe(player.other()).keyword_choice.unwrap();
    assert_eq!(choice.choices.len(), 5);
    act(&mut game, Action::ChooseKeyword { index: 0 });
    settle(&mut game);
    assert!(
        game.object_view(bear)
            .keywords
            .contains(Keywords::protection_from_color(ChoiceColor::White))
    );
    assert!(!game.object_view(bear).tapped);
    assert_eq!(game.state.players[player.index()].library.len(), initial);
}

#[test]
fn skyclave_apparition_links_exile_to_a_token_for_the_actual_card_owner() {
    let player = Player::P0;
    let mut game = scenario(player);
    let stolen_by_opponent = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.record_control(game.object_ref(stolen_by_opponent), player.other(), None);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let costly = put(&mut game, player.other(), "Serra Angel", Zone::Battlefield);
    let land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let apparition = put(&mut game, player, "Skyclave Apparition", Zone::Hand);
    cast(&mut game, apparition, None);
    pass_pair(&mut game);
    for invalid in [costly, land, own] {
        reject(&mut game, target(invalid));
    }
    let mut declined = game.clone();
    act(&mut declined, Action::FinishTargets);
    settle(&mut declined);
    assert_eq!(
        declined.object_view(stolen_by_opponent).zone,
        Zone::Battlefield
    );
    act(&mut game, target(stolen_by_opponent));
    settle(&mut game);
    assert_eq!(game.object_view(stolen_by_opponent).zone, Zone::Exile);
    let spell = put(&mut game, player, "Unsummon", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(apparition)));
    settle(&mut game);
    assert_eq!(game.object_view(stolen_by_opponent).zone, Zone::Exile);
    let ours = tokens(&game, player, "@token/znr-illusion");
    assert_eq!(ours.len(), 1);
    assert_eq!(stats(&game, ours[0]), (4, 4));
    assert!(game.object_view(ours[0]).has_subtype("Illusion"));
    assert!(tokens(&game, player.other(), "@token/znr-illusion").is_empty());
}

#[test]
fn squad_commander_and_shepherd_sample_the_full_party_at_their_own_triggers() {
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Brinebarrow Intruder", Zone::Battlefield);
    put(&mut game, player, "Academy Loremaster", Zone::Battlefield);
    let warrior = put(
        &mut game,
        player,
        "Cliffhaven Sell-Sword",
        Zone::Battlefield,
    );
    let shepherd = put(&mut game, player, "Shepherd of Heroes", Zone::Hand);
    let squad = put(&mut game, player, "Squad Commander", Zone::Hand);
    let foreign = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    cast(&mut game, shepherd, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 28);
    assert!(
        game.object_view(shepherd)
            .keywords
            .contains(Keywords::FLYING)
    );
    cast(&mut game, squad, None);
    settle(&mut game);
    let cohort = tokens(&game, player, "@token/znr-kor-warrior");
    assert_eq!(cohort.len(), 4);
    for &id in &cohort {
        assert_eq!(stats(&game, id), (1, 1));
        assert!(game.object_view(id).has_subtype("Kor"));
    }

    let mut short = game.clone();
    assert!(short.move_object(shepherd, Zone::Hand).moved);
    pass_pair(&mut short);
    settle(&mut short);
    assert_eq!(stats(&short, warrior), (3, 1));
    pass_pair(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, warrior), (4, 1));
    for id in [squad, warrior, shepherd].into_iter().chain(cohort) {
        assert!(
            game.object_view(id)
                .keywords
                .contains(Keywords::INDESTRUCTIBLE)
        );
    }
    assert!(
        !game
            .object_view(foreign)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}

#[test]
fn tazeem_raptor_can_return_a_stolen_land_to_its_owner_or_decline() {
    let player = Player::P1;
    let mut game = scenario(player);
    let land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let foreign = put(&mut game, player.other(), "Plains", Zone::Battlefield);
    let raptor = put(&mut game, player, "Tazeem Raptor", Zone::Hand);
    game.record_control(game.object_ref(land), player, None);
    cast(&mut game, raptor, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::FinishEffectChoice);
    assert_eq!(decline.object_view(land).zone, Zone::Battlefield);
    let wrong = effect_choice(&game, foreign);
    reject(&mut game, wrong);
    let paid = effect_choice(&game, land);
    act(&mut game, paid);
    settle(&mut game);
    assert!(game.object_view(raptor).keywords.contains(Keywords::FLYING));
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert_eq!(game.object_view(land).owner, player.other());
}

#[test]
fn tazri_uses_distinct_party_members_then_offers_a_private_restricted_top_window() {
    let player = Player::P0;
    let mut game = scenario(player);
    let tazri = put(&mut game, player, "Tazri, Beacon of Unity", Zone::Hand);
    put(&mut game, player, "Mistwalker", Zone::Battlefield);
    put(
        &mut game,
        player,
        "Priest of Ancient Lore",
        Zone::Battlefield,
    );
    put(&mut game, player, "Brinebarrow Intruder", Zone::Battlefield);
    put(
        &mut game,
        player,
        "Cliffhaven Sell-Sword",
        Zone::Battlefield,
    );
    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 0];
    cast(&mut game, tazri, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    let cleric = put(&mut game, player, "Priest of Ancient Lore", Zone::Library);
    let changeling = put(&mut game, player, "Mistwalker", Zone::Library);
    let outsider = put(&mut game, player, "Grizzly Bears", Zone::Library);
    game.state.players[player.index()].mana = [0, 1, 0, 1, 0, 3];
    reject(&mut game, activate(tazri));
    game.state.players[player.index()].mana = [0, 1, 0, 1, 0, 4];
    act(&mut game, activate(tazri));
    if game
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::ChooseActivationCost { .. }))
    {
        choose(&mut game, |action| {
            matches!(action, Action::ChooseActivationCost { .. })
        });
    }
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert!(game.observe(player.other()).library_selection.is_none());
    assert_eq!(
        game.observe(player)
            .library_selection
            .unwrap()
            .remaining
            .len(),
        6
    );
    reject(&mut game, Action::SelectLibrary { card: outsider });
    let mut decline = game.clone();
    act(&mut decline, Action::FinishLibrarySelection);
    assert_eq!(decline.object_view(cleric).zone, Zone::Library);
    act(&mut game, Action::SelectLibrary { card: cleric });
    act(&mut game, Action::SelectLibrary { card: changeling });
    act(&mut game, Action::FinishLibrarySelection);
    settle(&mut game);
    assert_eq!(game.object_view(cleric).zone, Zone::Hand);
    assert_eq!(game.object_view(changeling).zone, Zone::Hand);
    assert_eq!(game.object_view(outsider).zone, Zone::Library);
    assert_eq!(game.observe(player.other()).known_hand.len(), 2);
}

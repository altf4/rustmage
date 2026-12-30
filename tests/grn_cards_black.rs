//! Gameplay scenarios for the GRN black, artifact, land, and factory cards.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn cast_named(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, target);
    card
}

fn enter(game: &mut Game, name: &str) -> CardId {
    let card = cast_named(game, name, None);
    settle(game);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield, "{name}");
    card
}

fn announce_activation(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn choose_mana_clause(game: &mut Game) {
    if matches!(game.state.pending, Pending::ActivationCost { .. }) {
        choose(game, |action| {
            matches!(action, Action::ChooseActivationCost { .. })
        });
    }
}

fn finish_surveil(game: &mut Game) -> Vec<CardId> {
    let mut seen = Vec::new();
    while let Some(choice) = game.observe(P).library_choice {
        assert!(choice.surveil);
        assert!(game.observe(Q).library_choice.is_none());
        let card = choice.remaining.first().expect("surveil card").id;
        seen.push(card);
        act(
            game,
            Action::ArrangeLibrary {
                card,
                destination: LibraryDestination::Top,
            },
        );
    }
    seen
}

#[test]
fn black_creatures_enter_with_printed_stats_and_keywords() {
    for (name, power, toughness, keywords) in [
        ("Child of Night", 2, 1, Keywords::LIFELINK),
        ("Douser of Lights", 4, 5, Keywords::NONE),
        ("Hired Poisoner", 1, 1, Keywords::DEATHTOUCH),
        ("Kraul Raider", 2, 3, Keywords::MENACE),
        ("Bartizan Bats", 3, 1, Keywords::FLYING),
        ("Veiled Shade", 2, 2, Keywords::NONE),
    ] {
        let mut game = scenario(P);
        let card = enter(&mut game, name);
        assert_eq!(stats(&game, card), (power, toughness), "{name}");
        assert_eq!(game.keywords(card), keywords, "{name}");
        if name == "Veiled Shade" {
            announce_activation(&mut game, card, 0);
            pay(&mut game);
            settle(&mut game);
            assert_eq!(stats(&game, card), (3, 3));
        }
    }
}

#[test]
fn barrier_and_doom_whisperer_offer_actual_private_surveil_choices() {
    let mut barrier_game = scenario(P);
    let barrier = cast_named(&mut barrier_game, "Barrier of Bones", None);
    pass_pair(&mut barrier_game);
    pass_pair(&mut barrier_game);
    assert_eq!(stats(&barrier_game, barrier), (0, 3));
    assert!(barrier_game.keywords(barrier).contains(Keywords::DEFENDER));
    assert_eq!(finish_surveil(&mut barrier_game).len(), 1);

    let mut whisperer_game = scenario(P);
    let whisperer = enter(&mut whisperer_game, "Doom Whisperer");
    assert_eq!(stats(&whisperer_game, whisperer), (6, 6));
    assert!(
        whisperer_game
            .keywords(whisperer)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    announce_activation(&mut whisperer_game, whisperer, 0);
    pay(&mut whisperer_game);
    assert_eq!(whisperer_game.state.players[P.index()].life, 18);
    pass_pair(&mut whisperer_game);
    assert_eq!(finish_surveil(&mut whisperer_game).len(), 2);
    whisperer_game.state.players[P.index()].life = 1;
    reject(
        &mut whisperer_game,
        Action::AnnounceActivate {
            card: whisperer,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
}

#[test]
fn each_locket_taps_for_both_colors_and_supports_all_five_hybrid_payments() {
    for (name, first, second) in [
        ("Boros Locket", 3, 0),
        ("Dimir Locket", 1, 2),
        ("Golgari Locket", 2, 4),
        ("Izzet Locket", 1, 3),
        ("Selesnya Locket", 4, 0),
    ] {
        let mut game = scenario(P);
        let card = enter(&mut game, name);
        let unit = |color| {
            let mut mana = [0; 6];
            mana[color] = 1;
            mana
        };
        let outputs: Vec<_> = game
            .legal_actions()
            .into_iter()
            .filter_map(|action| match action {
                Action::ActivateMana {
                    card: source,
                    production,
                    ..
                } if source == card => Some(production),
                _ => None,
            })
            .collect();
        assert_eq!(outputs.len(), 2);
        assert!(outputs.contains(&unit(first)) && outputs.contains(&unit(second)));

        for first_units in 0..=4 {
            let mut branch = game.clone();
            let mut payment = [0; 6];
            payment[first] = first_units;
            payment[second] = 4 - first_units;
            branch.state.players[P.index()].mana = payment;
            announce_activation(&mut branch, card, 1);
            choose_mana_clause(&mut branch);
            act(&mut branch, Action::PayCosts { payment });
            assert_eq!(branch.object_view(card).zone, Zone::Graveyard);
            settle(&mut branch);
            assert_eq!(branch.state.players[P.index()].cards_drawn_this_turn, 2);
        }
    }
}

#[test]
fn creeping_chill_uses_the_same_life_and_damage_on_cast_and_paid_self_mill() {
    let mut cast_game = scenario(P);
    let chill = cast_named(&mut cast_game, "Creeping Chill", None);
    settle(&mut cast_game);
    assert_eq!(cast_game.object_view(chill).zone, Zone::Graveyard);
    assert_eq!(cast_game.state.players[P.index()].life, 23);
    assert_eq!(cast_game.state.players[Q.index()].life, 17);

    let mut mill_game = scenario(P);
    let chill = put(&mut mill_game, P, "Creeping Chill", Zone::Library);
    let wand = enter(&mut mill_game, "Wand of Vertebrae");
    announce_activation(&mut mill_game, wand, 0);
    pay(&mut mill_game);
    pass_pair(&mut mill_game);
    pass_pair(&mut mill_game);
    assert_eq!(mill_game.object_view(chill).zone, Zone::Graveyard);
    let mut declined = mill_game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.state.players[P.index()].life, 20);
    act(&mut mill_game, Action::ChooseOptional { accept: true });
    assert_eq!(mill_game.object_view(chill).zone, Zone::Exile);
    assert_eq!(mill_game.state.players[P.index()].life, 23);
    assert_eq!(mill_game.state.players[Q.index()].life, 17);
}

#[test]
fn deadly_visit_and_mephitic_vapors_change_the_board_before_surveil() {
    let mut visit = scenario(P);
    let victim = put(&mut visit, Q, "Hill Giant", Zone::Battlefield);
    cast_named(&mut visit, "Deadly Visit", Some(Target::Card(victim)));
    pass_pair(&mut visit);
    assert_eq!(visit.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(finish_surveil(&mut visit).len(), 2);

    let mut vapors = scenario(P);
    let ours = put(&mut vapors, P, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut vapors, Q, "Hill Giant", Zone::Battlefield);
    cast_named(&mut vapors, "Mephitic Vapors", None);
    pass_pair(&mut vapors);
    assert_eq!(stats(&vapors, ours), (1, 1));
    assert_eq!(stats(&vapors, theirs), (2, 2));
    assert_eq!(finish_surveil(&mut vapors).len(), 2);
}

#[test]
fn gruesome_menagerie_returns_the_available_exact_groups_together() {
    let mut game = scenario(P);
    let early = put(&mut game, P, "Hired Poisoner", Zone::Graveyard);
    let late = put(&mut game, P, "Warden of Evos Isle", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Child of Night", Zone::Graveyard);
    cast_named(&mut game, "Gruesome Menagerie", None);
    pass_pair(&mut game);
    let select = |game: &Game, card| Action::ChooseEffectObject {
        object: game.object_ref(card),
    };
    let out_of_order = select(&game, late);
    reject(&mut game, out_of_order);
    let first = select(&game, early);
    act(&mut game, first);
    assert_eq!(game.object_view(early).zone, Zone::Graveyard);
    let final_choice = select(&game, late);
    act(&mut game, final_choice);
    assert_eq!(game.object_view(early).zone, Zone::Battlefield);
    assert_eq!(game.object_view(late).zone, Zone::Battlefield);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
}

#[test]
fn plaguecrafter_sacrifices_itself_then_the_player_without_a_candidate_discards() {
    let mut game = scenario(P);
    let hand = put(&mut game, Q, "Opt", Zone::Hand);
    let source = cast_named(&mut game, "Plaguecrafter", None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let source_ref = game.object_ref(source);
    act(&mut game, Action::Sacrifice { object: source_ref });
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.actor(), Some(Q));
    act(&mut game, Action::Discard { card: hand });
    assert_eq!(game.object_view(hand).zone, Zone::Graveyard);
}

#[test]
fn vicious_rumors_deals_damage_then_discards_and_mills_before_life_gain() {
    let mut game = scenario(P);
    let hand = put(&mut game, Q, "Shock", Zone::Hand);
    let top = put(&mut game, Q, "Bear Cub", Zone::Library);
    cast_named(&mut game, "Vicious Rumors", None);
    pass_pair(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 19);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.object_view(top).zone, Zone::Library);
    act(&mut game, Action::Discard { card: hand });
    assert_eq!(game.object_view(hand).zone, Zone::Graveyard);
    assert_eq!(game.object_view(top).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 21);
}

#[test]
fn surveil_from_the_battlefield_drains_once_and_can_return_blood_operative() {
    let mut entry = scenario(P);
    let grave = put(&mut entry, Q, "Hill Giant", Zone::Graveyard);
    let entrant = cast_named(&mut entry, "Blood Operative", None);
    pass_pair(&mut entry);
    act(
        &mut entry,
        Action::ChooseTarget {
            target: Target::Card(grave),
        },
    );
    pass_pair(&mut entry);
    act(&mut entry, Action::ChooseOptional { accept: true });
    assert_eq!(entry.object_view(grave).zone, Zone::Exile);
    assert!(entry.keywords(entrant).contains(Keywords::LIFELINK));

    let mut game = scenario(P);
    let snitch = enter(&mut game, "Whispering Snitch");
    assert_eq!(stats(&game, snitch), (1, 3));
    let operative = put(&mut game, P, "Blood Operative", Zone::Graveyard);
    for first in [true, false] {
        cast_named(&mut game, "Barrier of Bones", None);
        pass_pair(&mut game);
        pass_pair(&mut game);
        assert_eq!(finish_surveil(&mut game).len(), 1);
        if first {
            while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
                choose(&mut game, |action| {
                    matches!(action, Action::PutTrigger { .. })
                });
            }
            for _ in 0..10 {
                if game.legal_actions().contains(&Action::PayResolutionLife) {
                    break;
                }
                act(&mut game, Action::Pass);
            }
            act(&mut game, Action::PayResolutionLife);
            assert_eq!(game.object_view(operative).zone, Zone::Hand);
        }
        settle(&mut game);
        assert_eq!(game.state.players[Q.index()].life, 19);
        assert_eq!(game.state.players[P.index()].life, 18);
    }
}

#[test]
fn chamber_sentry_counts_paid_colors_and_couples_the_two_printed_x_costs() {
    let mut game = scenario(P);
    let sentry = put(&mut game, P, "Chamber Sentry", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: sentry });
    act(&mut game, Action::ChooseX { value: 3 });
    act(
        &mut game,
        Action::PayCosts {
            payment: [1, 1, 1, 0, 0, 0],
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(sentry, CounterKind::PlusOne), 3);
    game.state.objects[sentry as usize].summoning_sick = false;

    announce_activation(&mut game, sentry, 0);
    reject(&mut game, Action::ChooseX { value: 4 });
    act(&mut game, Action::ChooseX { value: 2 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.counter_count(sentry, CounterKind::PlusOne), 1);

    game.move_object(sentry, Zone::Graveyard);
    announce_activation(&mut game, sentry, 1);
    act(
        &mut game,
        Action::PayCosts {
            payment: [1, 1, 1, 1, 1, 0],
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(sentry).zone, Zone::Hand);
}

#[test]
fn land_mana_providers_share_the_live_recipient_but_have_distinct_origins() {
    let mut game = scenario(P);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let providers =
        ["Chromatic Lantern", "Wrenn and Realmbreaker"].map(|name| enter(&mut game, name));
    let grants = providers.map(|id| game.object_ref(id));
    let tap = |card, grantor| Action::TapGrantedMana {
        card,
        grantor,
        production: [0, 1, 0, 0, 0, 0],
    };
    for grantor in grants {
        reject(&mut game, tap(creature, grantor));
        assert!(game.legal_actions().contains(&tap(land, grantor)));
    }
    for (gone, live) in [(0, 1), (1, 0)] {
        let mut child = game.clone();
        child.move_object(providers[gone], Zone::Graveyard);
        reject(&mut child, tap(land, grants[gone]));
        let before = child.state.players[P.index()].mana[1];
        act(&mut child, tap(land, grants[live]));
        assert_eq!(child.state.players[P.index()].mana[1], before + 1);
        assert!(child.object_view(land).tapped);
    }
}

#[test]
fn chromatic_lantern_grants_exact_lands_mana_and_only_forum_mana_pays_for_the_counter() {
    let mut lantern_game = scenario(P);
    let lantern = enter(&mut lantern_game, "Chromatic Lantern");
    let our_land = put(&mut lantern_game, P, "Forest", Zone::Battlefield);
    let their_land = put(&mut lantern_game, Q, "Forest", Zone::Battlefield);
    let output = [0, 1, 0, 0, 0, 0];
    let mut own_tap = lantern_game.clone();
    choose(&mut own_tap, |action| {
        matches!(action, Action::ActivateMana { card, production, .. }
            if *card == lantern && *production == output)
    });
    assert!(own_tap.object_view(lantern).tapped);
    assert_eq!(own_tap.state.players[P.index()].mana[1], 9);

    let grant = Action::TapGrantedMana {
        card: our_land,
        grantor: lantern_game.object_ref(lantern),
        production: output,
    };
    let foreign = Action::TapGrantedMana {
        card: their_land,
        grantor: lantern_game.object_ref(lantern),
        production: output,
    };
    reject(&mut lantern_game, foreign);
    let mut removed = lantern_game.clone();
    removed.move_object(lantern, Zone::Graveyard);
    reject(&mut removed, grant.clone());
    act(&mut lantern_game, grant);
    assert!(lantern_game.object_view(our_land).tapped);
    assert_eq!(lantern_game.state.players[P.index()].mana[1], 9);

    let mut forum_game = scenario(P);
    let forum = put(&mut forum_game, P, "Guildmages' Forum", Zone::Hand);
    act(&mut forum_game, Action::PlayLand { card: forum });
    let mut plain_game = forum_game.clone();
    let colorless = [0, 0, 0, 0, 0, 1];
    choose(&mut plain_game, |action| {
        matches!(action,
            Action::ActivateMana { card, ability: 0, production, .. }
            | Action::AnnounceMana { card, ability: 0, production, .. }
                if *card == forum && *production == colorless)
    });
    if plain_game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(&mut plain_game);
    }
    assert_eq!(plain_game.state.players[P.index()].mana[5], 9);
    forum_game.state.players[P.index()].mana = [0, 0, 1, 0, 0, 1];
    let red = [0, 0, 0, 1, 0, 0];
    choose(&mut forum_game, |action| match action {
        Action::AnnounceMana {
            card,
            ability: 1,
            production,
            ..
        }
        | Action::ActivateMana {
            card,
            ability: 1,
            production,
            ..
        } => *card == forum && *production == red,
        _ => false,
    });
    if forum_game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        act(
            &mut forum_game,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 0, 1],
            },
        );
    }
    let gold = cast_named(&mut forum_game, "Dreadhorde Butcher", None);
    settle(&mut forum_game);
    assert_eq!(forum_game.counter_count(gold, CounterKind::PlusOne), 1);
}

#[test]
fn gatekeeper_and_glaive_count_only_the_relevant_controllers_actual_gates() {
    let mut game = scenario(P);
    let earlier = put(&mut game, P, "Boros Guildgate", Zone::Battlefield);
    let later = put(&mut game, P, "Izzet Guildgate", Zone::Battlefield);
    put(&mut game, Q, "Dimir Guildgate", Zone::Battlefield);
    let gargoyle = enter(&mut game, "Gatekeeper Gargoyle");
    assert_eq!(game.counter_count(gargoyle, CounterKind::PlusOne), 2);
    assert_eq!(stats(&game, gargoyle), (5, 5));
    let glaive = enter(&mut game, "Glaive of the Guildpact");
    announce_activation(&mut game, glaive, 0);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(gargoyle),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, gargoyle), (7, 5));
    assert!(
        game.keywords(gargoyle)
            .contains(Keywords::VIGILANCE.union(Keywords::MENACE))
    );
    game.move_object(earlier, Zone::Graveyard);
    assert_eq!(stats(&game, gargoyle), (6, 5));
    game.move_object(later, Zone::Graveyard);
    assert_eq!(stats(&game, gargoyle), (5, 5));
}

#[test]
fn monument_grows_for_cast_gold_spells_and_ritual_of_soot_checks_creature_mana_value() {
    let mut game = scenario(P);
    let monument = enter(&mut game, "Rampaging Monument");
    assert_eq!(game.counter_count(monument, CounterKind::PlusOne), 3);
    assert!(game.keywords(monument).contains(Keywords::TRAMPLE));
    let gold = enter(&mut game, "Dreadhorde Butcher");
    assert_eq!(game.counter_count(monument, CounterKind::PlusOne), 4);
    let low = put(&mut game, Q, "Warden of Evos Isle", Zone::Battlefield);
    let high = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    cast_named(&mut game, "Ritual of Soot", None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(gold).zone, Zone::Graveyard);
    assert_eq!(game.object_view(low).zone, Zone::Graveyard);
    assert_eq!(game.object_view(high).zone, Zone::Battlefield);
    assert_eq!(game.object_view(monument).zone, Zone::Battlefield);
}

#[test]
fn black_undergrowth_uses_only_owned_creature_cards_in_the_current_graveyard() {
    let mut game = scenario(P);
    put(&mut game, P, "Bear Cub", Zone::Graveyard);
    put(&mut game, P, "Hill Giant", Zone::Graveyard);
    put(&mut game, Q, "Hill Giant", Zone::Graveyard);
    put(&mut game, P, "Opt", Zone::Graveyard);
    let giant = cast_named(&mut game, "Lotleth Giant", None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(giant).zone, Zone::Battlefield);
    assert_eq!(game.state.players[Q.index()].life, 18);

    let painter = cast_named(&mut game, "Moodmark Painter", None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(giant),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(painter).zone, Zone::Battlefield);
    assert_eq!(stats(&game, giant), (8, 5));
    assert!(game.keywords(giant).contains(Keywords::MENACE));

    let eligible = put(&mut game, P, "Dead Weight", Zone::Library);
    let expensive = put(&mut game, P, "Bedevil", Zone::Library);
    let nonblack = put(&mut game, P, "Shock", Zone::Library);
    cast_named(&mut game, "Mausoleum Secrets", None);
    pass_pair(&mut game);
    for card in [expensive, nonblack] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::ChooseSearch { card: eligible });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(eligible).zone, Zone::Hand);
    assert!(
        game.observe(Q)
            .known_hand
            .contains(&game.object_ref(eligible))
    );
}

#[test]
fn necrotic_wound_shrinks_an_exact_target_and_replaces_its_later_death() {
    let mut game = scenario(P);
    put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    cast_named(&mut game, "Necrotic Wound", Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(stats(&game, victim), (2, 2));
    cast_named(&mut game, "Shock", Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Exile);
}

#[test]
fn price_of_fame_discounts_the_legendary_creature_and_keeps_surveil() {
    let mut game = scenario(P);
    game.state.players[P.index()].mana = [0, 0, 1, 0, 0, 1];
    let ordinary = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let legendary = put(&mut game, Q, "Atemsis, All-Seeing", Zone::Battlefield);
    let source = put(&mut game, P, "Price of Fame", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: source });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ordinary),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(legendary),
        },
    );
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 0, 1, 0, 0, 1],
        },
    );
    pass_pair(&mut game);
    assert_eq!(game.object_view(legendary).zone, Zone::Graveyard);
    assert_eq!(game.object_view(ordinary).zone, Zone::Battlefield);
    assert_eq!(finish_surveil(&mut game).len(), 2);
}

#[test]
fn kraul_swarm_discards_only_a_creature_and_returns_from_the_graveyard() {
    let mut game = scenario(P);
    let swarm = put(&mut game, P, "Kraul Swarm", Zone::Graveyard);
    let creature = put(&mut game, P, "Child of Night", Zone::Hand);
    let noncreature = put(&mut game, P, "Opt", Zone::Hand);
    announce_activation(&mut game, swarm, 0);
    let invalid = Action::ChooseAdditionalCost {
        object: game.object_ref(noncreature),
    };
    reject(&mut game, invalid);
    let selected = Action::ChooseAdditionalCost {
        object: game.object_ref(creature),
    };
    act(&mut game, selected);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(game.object_view(swarm).zone, Zone::Hand);
    cast(&mut game, swarm, None);
    settle(&mut game);
    assert!(game.keywords(swarm).contains(Keywords::FLYING));
}

#[test]
fn wand_of_vertebrae_pays_exact_exile_and_shuffles_selected_owned_grave_cards() {
    let mut game = scenario(P);
    let wand = enter(&mut game, "Wand of Vertebrae");
    let first = put(&mut game, P, "Shock", Zone::Graveyard);
    let second = put(&mut game, P, "Opt", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    announce_activation(&mut game, wand, 1);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    for card in [first, second] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    assert_eq!(game.object_view(wand).zone, Zone::Exile);
    settle(&mut game);
    for card in [first, second] {
        assert_eq!(game.object_view(card).zone, Zone::Library);
    }
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
}

#[test]
fn never_happened_and_pilfering_imp_separate_revealed_hand_and_graveyard() {
    let mut never = scenario(P);
    let hand = put(&mut never, Q, "Opt", Zone::Hand);
    let land = put(&mut never, Q, "Forest", Zone::Hand);
    let graveyard = put(&mut never, Q, "Bear Cub", Zone::Graveyard);
    cast_named(&mut never, "Never Happened", Some(Target::Player(Q)));
    pass_pair(&mut never);
    let hand_ref = never.object_ref(hand);
    assert!(never.observe(P).known_hand.contains(&hand_ref));
    let grave_ref = never.object_ref(graveyard);
    choose(&mut never, |action| {
        matches!(action, Action::ChooseHandCard { object: Some(object) } if *object == grave_ref)
            || matches!(action, Action::ChooseEffectObject { object } if *object == grave_ref)
    });
    assert_eq!(never.object_view(graveyard).zone, Zone::Exile);
    assert_eq!(never.object_view(hand).zone, Zone::Hand);
    assert_eq!(never.object_view(land).zone, Zone::Hand);

    let mut imp_game = scenario(P);
    let imp = put(&mut imp_game, P, "Pilfering Imp", Zone::Battlefield);
    let spell = put(&mut imp_game, Q, "Shock", Zone::Hand);
    let land = put(&mut imp_game, Q, "Forest", Zone::Hand);
    assert!(imp_game.keywords(imp).contains(Keywords::FLYING));
    announce_activation(&mut imp_game, imp, 0);
    act(
        &mut imp_game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    pay(&mut imp_game);
    assert_eq!(imp_game.object_view(imp).zone, Zone::Graveyard);
    pass_pair(&mut imp_game);
    let land_choice = Action::ChooseRevealedDiscard {
        object: imp_game.object_ref(land),
    };
    reject(&mut imp_game, land_choice);
    let spell_choice = Action::ChooseRevealedDiscard {
        object: imp_game.object_ref(spell),
    };
    act(&mut imp_game, spell_choice);
    assert_eq!(imp_game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(imp_game.object_view(land).zone, Zone::Hand);
}

#[test]
fn severed_strands_uses_sacrificed_toughness_and_spinal_centipede_targets_an_ally() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Severed Strands", Zone::Hand);
    let paid = put(&mut game, P, "Spinal Centipede", Zone::Battlefield);
    let ally = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.add_counter(paid, CounterKind::PlusOne, 2);

    act(&mut game, Action::AnnounceCast { card: source });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if game.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(&mut game, Action::BeginOrderedCosts);
    }
    let selected = Action::ChooseAdditionalCost {
        object: game.object_ref(paid),
    };
    if game.legal_actions().contains(&selected) {
        act(&mut game, selected.clone());
    }
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(&mut game);
    }
    if game.legal_actions().contains(&selected) {
        act(&mut game, selected);
    }
    assert_eq!(game.object_view(paid).zone, Zone::Graveyard);
    let allied_target = Action::ChooseTarget {
        target: Target::Card(ally),
    };
    if game.legal_actions().contains(&allied_target) {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        act(&mut game, allied_target);
    }
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    assert_eq!(game.state.players[P.index()].life, 24);
}

#[test]
fn undercity_necrolisk_sacrifices_another_creature_for_its_counter_and_menace() {
    let mut game = scenario(P);
    let creature = enter(&mut game, "Undercity Necrolisk");
    let other = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    announce_activation(&mut game, creature, 0);
    if game.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(&mut game, Action::BeginOrderedCosts);
    }
    let source = Action::ChooseAdditionalCost {
        object: game.object_ref(creature),
    };
    reject(&mut game, source);
    let selected = Action::ChooseAdditionalCost {
        object: game.object_ref(other),
    };
    if game.legal_actions().contains(&selected) {
        act(&mut game, selected.clone());
    }
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(&mut game);
    }
    if game.legal_actions().contains(&selected) {
        act(&mut game, selected);
    }
    settle(&mut game);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 1);
    assert!(game.keywords(creature).contains(Keywords::MENACE));
}

#[test]
fn grn_factories_preserve_their_colors_keywords_and_command_triggers() {
    let mut tokens = scenario(P);
    for (id, stats, colors, keywords) in [
        (11678, (1, 1), 2, Keywords::FLYING),
        (11679, (1, 1), 20, Keywords::NONE),
        (11680, (2, 2), 17, Keywords::VIGILANCE),
    ] {
        let factory = Card::from_catalogue_id(id);
        tokens.create_tokens(P, factory, 1, false);
        let token = tokens
            .controlled_token_ids(P)
            .find(|&object| tokens.object_view(object).card == factory)
            .unwrap();
        let view = tokens.object_view(token);
        assert_eq!((view.power, view.toughness), stats);
        assert_eq!(view.colors, colors);
        assert_eq!(view.keywords, keywords);
    }

    let mut ral = scenario(P);
    ral.create_emblem(P, Card::from_catalogue_id(11681));
    cast_named(&mut ral, "Shock", Some(Target::Player(Q)));
    act(
        &mut ral,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    settle(&mut ral);
    assert_eq!(ral.state.players[Q.index()].life, 14);
    assert_eq!(ral.state.players[P.index()].cards_drawn_this_turn, 2);

    let mut vraska = scenario(P);
    vraska.create_emblem(P, Card::from_catalogue_id(11682));
    let attacker = put(&mut vraska, P, "Bear Cub", Zone::Battlefield);
    while vraska.state.pending != Pending::Attackers {
        act(&mut vraska, Action::Pass);
    }
    act(&mut vraska, Action::Attack { card: attacker });
    act(&mut vraska, Action::FinishAttackers);
    for _ in 0..20 {
        if vraska.outcome().is_some() {
            break;
        }
        if vraska.legal_actions().contains(&Action::FinishBlockers) {
            act(&mut vraska, Action::FinishBlockers);
        } else {
            act(&mut vraska, Action::Pass);
        }
    }
    assert!(vraska.outcome().is_some());
    assert_eq!(vraska.state.players[Q.index()].life, 18);
}

#[test]
fn grn_reprint_lands_keep_their_printed_entry_routes() {
    for name in [
        "Boros Guildgate",
        "Dimir Guildgate",
        "Golgari Guildgate",
        "Izzet Guildgate",
        "Selesnya Guildgate",
    ] {
        let mut game = scenario(P);
        let card = put(&mut game, P, name, Zone::Hand);
        act(&mut game, Action::PlayLand { card });
        assert!(game.object_view(card).tapped);
        assert!(game.has_subtype(card, "Gate"));
    }
    for name in [
        "Overgrown Tomb",
        "Sacred Foundry",
        "Steam Vents",
        "Temple Garden",
        "Watery Grave",
    ] {
        let mut game = scenario(P);
        let card = put(&mut game, P, name, Zone::Hand);
        act(&mut game, Action::PlayLand { card });
        let mut tapped = game.clone();
        act(&mut tapped, Action::ChooseEntryLife { pay: false });
        assert!(tapped.object_view(card).tapped);
        act(&mut game, Action::ChooseEntryLife { pay: true });
        assert!(!game.object_view(card).tapped);
        assert_eq!(game.state.players[P.index()].life, 18);
    }
}

#[test]
fn canonical_black_and_artifact_reprints_preserve_discards_auras_deaths_and_costs() {
    let mut rat_game = scenario(P);
    let hand = put(&mut rat_game, Q, "Opt", Zone::Hand);
    cast_named(&mut rat_game, "Burglar Rat", None);
    pass_pair(&mut rat_game);
    pass_pair(&mut rat_game);
    act(&mut rat_game, Action::Discard { card: hand });
    assert_eq!(rat_game.object_view(hand).zone, Zone::Graveyard);

    let mut weight = scenario(P);
    let victim = put(&mut weight, Q, "Hill Giant", Zone::Battlefield);
    cast_named(&mut weight, "Dead Weight", Some(Target::Card(victim)));
    settle(&mut weight);
    assert_eq!(stats(&weight, victim), (1, 1));

    let mut reaper = scenario(P);
    enter(&mut reaper, "Midnight Reaper");
    let body = put(&mut reaper, P, "Bear Cub", Zone::Battlefield);
    cast_named(&mut reaper, "Shock", Some(Target::Card(body)));
    settle(&mut reaper);
    assert_eq!(reaper.state.players[P.index()].life, 19);
    assert_eq!(reaper.state.players[P.index()].cards_drawn_this_turn, 1);

    let mut dart_game = scenario(P);
    let dart = enter(&mut dart_game, "Silent Dart");
    let target = put(&mut dart_game, Q, "Hill Giant", Zone::Battlefield);
    announce_activation(&mut dart_game, dart, 0);
    act(
        &mut dart_game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(&mut dart_game);
    assert_eq!(dart_game.object_view(dart).zone, Zone::Graveyard);
    settle(&mut dart_game);
    assert_eq!(dart_game.object_view(target).zone, Zone::Graveyard);
}

#[test]
fn canonical_basics_and_gateway_plaza_pay_their_distinct_mana_routes() {
    for (color, name) in ["Plains", "Island", "Swamp", "Mountain", "Forest"]
        .into_iter()
        .enumerate()
    {
        let mut game = scenario(P);
        let card = put(&mut game, P, name, Zone::Hand);
        game.state.players[P.index()].mana = [0; 6];
        act(&mut game, Action::PlayLand { card });
        act(&mut game, Action::TapMana { card });
        let mut expected = [0; 6];
        expected[color] = 1;
        assert_eq!(game.state.players[P.index()].mana, expected);
    }
    let mut plaza = scenario(P);
    let card = put(&mut plaza, P, "Gateway Plaza", Zone::Hand);
    act(&mut plaza, Action::PlayLand { card });
    pass_pair(&mut plaza);
    let mut unpaid = plaza.clone();
    act(&mut unpaid, Action::DeclineResolutionMana);
    settle(&mut unpaid);
    assert_eq!(unpaid.object_view(card).zone, Zone::Graveyard);

    act(
        &mut plaza,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    settle(&mut plaza);
    assert_eq!(plaza.object_view(card).zone, Zone::Battlefield);
    assert!(plaza.object_view(card).tapped);
}

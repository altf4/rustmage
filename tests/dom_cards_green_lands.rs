//! Played Dominaria green creature, grouped payment, and token rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const SAPROLING: Card = Card::from_catalogue_id(6979);
const PLUS: CounterKind = CounterKind::PlusOne;

fn announce_ability(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn announce_kicker(game: &mut Game, card: CardId, kicked: bool) {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseKicker { pay: kicked });
}

fn resolve_kicker(game: &mut Game, card: CardId, kicked: bool) {
    announce_kicker(game, card, kicked);
    pay(game);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().kicker,
        Some(kicked)
    );
    settle(game);
}

fn mana(card: CardId, ability: u16, payment: Mana, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        counter_payment: Counters::default(),
        payment,
        production,
    }
}

fn additional(game: &Game, card: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn advance_turn(game: &mut Game, active: Player, previous: u32) {
    for _ in 0..80 {
        if game.state.active == active && game.state.turn > previous {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("next turn did not begin");
}

fn saprolings(game: &Game, player: Player) -> Vec<CardId> {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).card == SAPROLING)
        .collect()
}

#[test]
fn kicked_creatures_enter_with_only_their_printed_counters() {
    for (name, base, keywords) in [
        ("Baloth Gorger", (4, 4), Keywords::NONE),
        (
            "Untamed Kavu",
            (2, 2),
            Keywords::VIGILANCE.union(Keywords::TRAMPLE),
        ),
    ] {
        let mut game = scenario(P);
        let creature = put(&mut game, P, name, Zone::Hand);
        let mut ordinary = game.clone();
        resolve_kicker(&mut ordinary, creature, false);
        assert_eq!(stats(&ordinary, creature), base);
        assert_eq!(ordinary.counter_count(creature, PLUS), 0);
        resolve_kicker(&mut game, creature, true);
        assert_eq!(game.counter_count(creature, PLUS), 3);
        assert_eq!(stats(&game, creature), (base.0 + 3, base.1 + 3));
        assert!(game.keywords(creature).contains(keywords));
        game.move_object(creature, Zone::Exile);
        game.move_object(creature, Zone::Battlefield);
        assert_eq!(stats(&game, creature), base);
    }
}

#[test]
fn elfhame_druid_has_distinct_ordinary_and_kicked_spell_mana() {
    const GREEN: Mana = [0, 0, 0, 0, 1, 0];
    const KICKED_MANA: Mana = [0, 0, 0, 0, 2, 0];
    let mut game = scenario(P);
    let druid = put(&mut game, P, "Elfhame Druid", Zone::Battlefield);
    let kavu = put(&mut game, P, "Untamed Kavu", Zone::Hand);
    let bear = put(&mut game, P, "Bear Cub", Zone::Hand);
    game.state.players[P.index()].mana = [0; 6];

    let mut ordinary = game.clone();
    act(&mut ordinary, mana(druid, 0, [0; 6], GREEN));
    assert_eq!(ordinary.state.players[P.index()].mana, GREEN);
    assert!(ordinary.object_view(druid).tapped);

    let mut floated = game.clone();
    act(&mut floated, mana(druid, 1, [0; 6], KICKED_MANA));
    assert!(
        floated
            .observe(P)
            .mana_lots
            .iter()
            .any(|lot| lot.restriction == ManaRestrictionView::KickedSpell
                && lot.amounts == KICKED_MANA)
    );
    reject(&mut floated, Action::AnnounceCast { card: bear });

    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 3];
    announce_kicker(&mut game, kavu, true);
    act(&mut game, mana(druid, 1, [0; 6], KICKED_MANA));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(kavu, PLUS), 3);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn fungal_plots_exiles_one_creature_card_and_sacrifices_only_own_saprolings() {
    let mut game = scenario(P);
    let plots = put(&mut game, P, "Fungal Plots", Zone::Hand);
    let creature = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let foreign = put(&mut game, P.other(), "Grizzly Bears", Zone::Graveyard);
    let spell = put(&mut game, P, "Shock", Zone::Graveyard);
    let nonsaproling = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy_token = spawn(&mut game, P.other(), SAPROLING, Zone::Battlefield);
    let migration = put(&mut game, P, "Saproling Migration", Zone::Hand);
    cast(&mut game, plots, None);
    settle(&mut game);

    announce_ability(&mut game, plots, 0);
    for wrong in [spell, foreign] {
        let choice = additional(&game, wrong);
        reject(&mut game, choice);
    }
    let payment = additional(&game, creature);
    act(&mut game, payment);
    pay(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Exile);
    settle(&mut game);
    assert_eq!(saprolings(&game, P).len(), 1);

    resolve_kicker(&mut game, migration, false);
    let eligible = saprolings(&game, P);
    assert_eq!(eligible.len(), 3);
    let hand = game.hand_count(P);
    announce_ability(&mut game, plots, 1);
    for wrong in [nonsaproling, enemy_token] {
        let choice = additional(&game, wrong);
        reject(&mut game, choice);
    }
    let first = additional(&game, eligible[0]);
    let second = additional(&game, eligible[1]);
    act(&mut game, first.clone());
    reject(&mut game, first);
    act(&mut game, second);
    pay(&mut game);
    assert_eq!(saprolings(&game, P).len(), 1);
    assert_eq!(game.state.players[P.index()].life, 20);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 22);
    assert_eq!(game.hand_count(P), hand + 1);
    assert_eq!(saprolings(&game, P.other()), vec![enemy_token]);
}

#[test]
fn krosan_druid_gains_ten_only_from_a_kicked_entry() {
    let mut game = scenario(P);
    let druid = put(&mut game, P, "Krosan Druid", Zone::Hand);
    let mut ordinary = game.clone();
    resolve_kicker(&mut ordinary, druid, false);
    assert_eq!(ordinary.state.players[P.index()].life, 20);
    resolve_kicker(&mut game, druid, true);
    assert_eq!(game.state.players[P.index()].life, 30);
    game.move_object(druid, Zone::Exile);
    game.move_object(druid, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 30);
}

#[test]
fn llanowar_envoy_filters_colored_mana_without_tapping() {
    let mut game = scenario(P);
    let envoy = put(&mut game, P, "Llanowar Envoy", Zone::Hand);
    let bounce = put(&mut game, P, "Unsummon", Zone::Hand);
    cast(&mut game, envoy, None);
    settle(&mut game);
    game.state.objects[envoy as usize].tapped = true;
    game.state.players[P.index()].mana = [0, 0, 0, 0, 1, 1];
    act(
        &mut game,
        mana(envoy, 0, [0, 0, 0, 0, 1, 1], [0, 1, 0, 0, 0, 0]),
    );
    assert_eq!(game.state.players[P.index()].mana, [0, 1, 0, 0, 0, 0]);
    cast(&mut game, bounce, Some(Target::Card(envoy)));
    settle(&mut game);
    assert_eq!(game.object_view(envoy).zone, Zone::Hand);
}

#[test]
fn marwyn_observes_other_own_elf_entries_and_uses_live_power() {
    let mut game = scenario(P);
    let marwyn = put(&mut game, P, "Marwyn, the Nurturer", Zone::Hand);
    let own_elf = put(&mut game, P, "Llanowar Elves", Zone::Hand);
    let rival = put(&mut game, P.other(), "Llanowar Elves", Zone::Hand);
    let growth = put(&mut game, P, "Titanic Growth", Zone::Hand);
    let forest = put(&mut game, P, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: forest });
    cast(&mut game, marwyn, None);
    settle(&mut game);
    assert_eq!(game.counter_count(marwyn, PLUS), 0);
    game.move_object(rival, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.counter_count(marwyn, PLUS), 0);
    cast(&mut game, own_elf, None);
    settle(&mut game);
    assert_eq!(game.counter_count(marwyn, PLUS), 1);
    let previous = game.state.turn;
    advance_turn(&mut game, P, previous);
    act(&mut game, Action::TapMana { card: forest });
    act(&mut game, Action::TapMana { card: own_elf });
    cast(&mut game, growth, Some(Target::Card(marwyn)));
    settle(&mut game);
    assert_eq!(stats(&game, marwyn).0, 6);
    game.state.players[P.index()].mana = [0; 6];
    act(&mut game, mana(marwyn, 0, [0; 6], [0, 0, 0, 0, 6, 0]));
    assert_eq!(game.state.players[P.index()].mana[4], 6);
}

#[test]
fn multani_counts_controlled_and_owned_lands_and_pays_an_exact_return_cost() {
    let mut game = scenario(P);
    let multani = put(&mut game, P, "Multani, Yavimaya's Avatar", Zone::Hand);
    let own = put(&mut game, P, "Forest", Zone::Battlefield);
    let borrowed = put(&mut game, P.other(), "Island", Zone::Battlefield);
    let foreign = put(&mut game, P.other(), "Mountain", Zone::Battlefield);
    put(&mut game, P, "Swamp", Zone::Graveyard);
    put(&mut game, P.other(), "Swamp", Zone::Graveyard);
    game.change_controller(game.object_ref(borrowed), P);
    assert_eq!(stats(&game, multani), (0, 0));
    cast(&mut game, multani, None);
    settle(&mut game);
    assert_eq!(stats(&game, multani), (3, 3));
    assert!(
        game.keywords(multani)
            .contains(Keywords::REACH.union(Keywords::TRAMPLE))
    );
    let kill = put(&mut game, P, "Murder", Zone::Hand);
    cast(&mut game, kill, Some(Target::Card(multani)));
    settle(&mut game);
    assert_eq!(game.object_view(multani).zone, Zone::Graveyard);
    assert_eq!(stats(&game, multani), (0, 0));

    announce_ability(&mut game, multani, 0);
    let forbidden = additional(&game, foreign);
    reject(&mut game, forbidden);
    let first = additional(&game, own);
    let second = additional(&game, borrowed);
    act(&mut game, first);
    assert_eq!(game.object_view(own).zone, Zone::Battlefield);
    act(&mut game, second);
    pay(&mut game);
    assert_eq!(game.object_view(multani).zone, Zone::Graveyard);
    assert_eq!(game.object_view(borrowed).zone, Zone::Hand);
    assert_eq!(game.object_view(borrowed).owner, P.other());
    settle(&mut game);
    assert_eq!(game.object_view(multani).zone, Zone::Hand);
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.object_view(foreign).zone, Zone::Battlefield);
}

#[test]
fn saproling_migration_and_spore_swarm_create_only_the_printed_token_quantities() {
    for (name, kicked, expected) in [
        ("Saproling Migration", Some(false), 2),
        ("Saproling Migration", Some(true), 4),
        ("Spore Swarm", None, 3),
    ] {
        let mut game = scenario(P);
        let card = put(&mut game, P, name, Zone::Hand);
        if let Some(kicked) = kicked {
            resolve_kicker(&mut game, card, kicked);
        } else {
            cast(&mut game, card, None);
            settle(&mut game);
        }
        let made = saprolings(&game, P);
        assert_eq!(made.len(), expected, "{name}");
        for id in made {
            let view = game.object_view(id);
            assert_eq!((view.power, view.toughness), (1, 1));
            assert_eq!(view.colors, 1 << 4);
            assert!(!view.tapped);
        }
    }
}

#[test]
fn song_of_freyalise_grants_current_creatures_mana_then_counters_and_keywords() {
    let mut game = scenario(P);
    let song = put(&mut game, P, "Song of Freyalise", Zone::Hand);
    let recipient = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, song, None);
    settle(&mut game);
    let first = game.object_ref(recipient);
    let rows = game.observe(P).self_granted_abilities.unwrap();
    let grant = rows.iter().find(|row| row.recipient == first).unwrap();
    assert_eq!(grant.expires_at_next_turn_of, Some(P));
    assert_eq!(rows.len(), 1);
    let previous = game.state.turn;
    advance_turn(&mut game, P.other(), previous);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::AnnounceSelfGrantedMana {
            source: first,
            grant_timestamp: grant.timestamp,
            counter_payment: Counters::default(),
            production: [0, 1, 0, 0, 0, 0],
        },
    );
    pay(&mut game);
    assert_eq!(game.state.players[P.index()].mana[1], 1);

    let previous = game.state.turn;
    advance_turn(&mut game, P, previous);
    let late = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    game.begin_step(Step::Main1);
    game.give_priority();
    game.prepare_triggers();
    settle(&mut game);
    assert!(
        game.observe(P)
            .self_granted_abilities
            .unwrap()
            .iter()
            .any(|row| row.recipient == game.object_ref(late))
    );

    game.begin_step(Step::Main1);
    game.give_priority();
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(song).zone, Zone::Graveyard);
    for id in [recipient, late] {
        assert_eq!(game.counter_count(id, PLUS), 1);
        assert!(
            game.keywords(id).contains(
                Keywords::VIGILANCE
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::INDESTRUCTIBLE)
            )
        );
    }
    assert_eq!(game.counter_count(opposing, PLUS), 0);
    assert!(!game.keywords(opposing).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn sporecrown_thallid_buffs_the_union_of_other_controlled_fungi_and_saprolings() {
    let mut game = scenario(P);
    let thallid = put(&mut game, P, "Sporecrown Thallid", Zone::Battlefield);
    let sapherd = put(&mut game, P, "Yavimaya Sapherd", Zone::Hand);
    let changeling = put(&mut game, P, "Masked Vandal", Zone::Battlefield);
    let opposing = spawn(&mut game, P.other(), SAPROLING, Zone::Battlefield);
    cast(&mut game, sapherd, None);
    settle(&mut game);
    assert_eq!(stats(&game, thallid), (2, 2));
    assert_eq!(stats(&game, sapherd), (3, 3));
    assert_eq!(stats(&game, changeling), (2, 4));
    assert_eq!(stats(&game, opposing), (1, 1));
    let tokens = saprolings(&game, P);
    assert_eq!(tokens.len(), 1);
    assert_eq!(stats(&game, tokens[0]), (2, 2));
    game.move_object(thallid, Zone::Graveyard);
    assert_eq!(stats(&game, tokens[0]), (1, 1));
    assert_eq!(stats(&game, sapherd), (2, 2));
}

#[test]
fn verdant_force_makes_saprolings_on_each_upkeep() {
    let mut game = scenario(P);
    let force = put(&mut game, P, "Verdant Force", Zone::Hand);
    cast(&mut game, force, None);
    settle(&mut game);
    assert_eq!(stats(&game, force), (7, 7));
    assert!(saprolings(&game, P).is_empty());
    for active in [P.other(), P] {
        game.state.active = active;
        game.begin_step(Step::Upkeep);
        game.give_priority();
        game.prepare_triggers();
        settle(&mut game);
        assert!(saprolings(&game, P.other()).is_empty());
    }
    assert_eq!(saprolings(&game, P).len(), 2);
}

#[test]
fn wild_onslaught_counts_the_live_controlled_creature_cohort_once() {
    for kicked in [false, true] {
        let mut game = scenario(P);
        let spell = put(&mut game, P, "Wild Onslaught", Zone::Hand);
        let existing = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let late = put(&mut game, P, "Bear Cub", Zone::Hand);
        let opponent = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
        let land = put(&mut game, P, "Forest", Zone::Battlefield);
        announce_kicker(&mut game, spell, kicked);
        pay(&mut game);
        game.move_object(late, Zone::Battlefield);
        settle(&mut game);
        for creature in [existing, late] {
            assert_eq!(
                game.counter_count(creature, PLUS),
                if kicked { 2 } else { 1 }
            );
        }
        assert_eq!(game.counter_count(opponent, PLUS), 0);
        assert_eq!(game.counter_count(land, PLUS), 0);
    }
}

#[test]
fn canonical_green_creatures_keep_their_printed_mana_keywords_and_stats() {
    let mut game = scenario(P);
    let elf = put(&mut game, P, "Llanowar Elves", Zone::Hand);
    assert_eq!(game.object_view(elf).card, Card::from_catalogue_id(8));
    cast(&mut game, elf, None);
    settle(&mut game);
    reject(&mut game, Action::TapMana { card: elf });
    let previous = game.state.turn;
    advance_turn(&mut game, P, previous);
    let prior = game.state.players[P.index()].mana[4];
    act(&mut game, Action::TapMana { card: elf });
    assert_eq!(game.state.players[P.index()].mana[4], prior + 1);

    for (name, id, printed, reach) in [
        ("Mammoth Spider", 10790, (3, 5), true),
        ("Primordial Wurm", 11085, (7, 6), false),
    ] {
        let mut game = scenario(P);
        let card = put(&mut game, P, name, Zone::Hand);
        assert_eq!(game.object_view(card).card, Card::from_catalogue_id(id));
        cast(&mut game, card, None);
        settle(&mut game);
        assert_eq!(stats(&game, card), printed);
        assert_eq!(game.keywords(card).contains(Keywords::REACH), reach);
    }
}

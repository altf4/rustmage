use crate::support::*;
use rustmage::{Card, CardName};
use rustmage_core::{cards::*, engine::*};

fn enter(g: &mut Game, p: Player, name: &str) -> CardId {
    let id = put(g, p, name, Zone::Hand);
    g.move_object(id, Zone::Battlefield);
    g.prepare_triggers();
    id
}
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn select(g: &mut Game, target: Target) {
    act(g, Action::ChooseTarget { target });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}
fn activate(g: &mut Game, id: CardId, slot: u16, t: Option<Target>) {
    let a = Action::AnnounceActivate {
        card: id,
        ability: slot,
        counter_payment: Counters::default(),
    };
    if g.legal_actions().contains(&a) {
        act(g, a);
        if let Some(v) = t {
            select(g, v);
        }
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(g);
        }
    } else {
        choose(
            g,
            |a| matches!(a,Action::Activate{card,ability,target,..} if *card==id&&*ability==slot&&*target==t),
        );
    }
}

#[test]
fn gwenna_and_battery_bearer_check_actual_cast_characteristics() {
    let p = Player::P0;
    let mut g = scenario(p);
    let gwenna = put(&mut g, p, "Gwenna, Eyes of Gaea", Zone::Battlefield);
    let battery = put(&mut g, p, "Battery Bearer", Zone::Battlefield);
    act(
        &mut g,
        Action::ActivateMana {
            card: gwenna,
            ability: 0,
            payment: [0; 6],
            production: [0, 1, 0, 0, 1, 0],
            counter_payment: Counters::default(),
        },
    );
    assert!(g.object_view(gwenna).tapped);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let grantor = g.object_ref(battery);
    act(
        &mut g,
        Action::TapGrantedMana {
            card: bear,
            grantor,
            production: [0, 0, 0, 0, 0, 1],
        },
    );
    assert!(g.object_view(bear).tapped);
    let spell = put(&mut g, p, "Rust Goliath", Zone::Hand);
    cast(&mut g, spell, None);
    while matches!(g.state.pending, Pending::ManaLotSpend { .. }) {
        choose(&mut g, |a| matches!(a, Action::ChooseManaLotSpend { .. }));
    }
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert!(!g.object_view(gwenna).tapped);
    assert_eq!(g.object_view(gwenna).counters.plus_one, 1);
    assert_eq!(g.hand_count(p), 1);
}

#[test]
fn tinkering_animates_only_a_noncreature_after_counters() {
    let p = Player::P0;
    for (name, base) in [("Forest", (2, 2)), ("Grizzly Bears", (4, 4))] {
        let mut g = scenario(p);
        let id = put(&mut g, p, name, Zone::Battlefield);
        g.state.objects[id as usize].tapped = true;
        let spell = put(&mut g, p, "Tawnos's Tinkering", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(id)));
        settle(&mut g);
        assert_eq!(g.object_view(id).counters.plus_one, 2);
        assert!(g.object_view(id).is_creature() && !g.object_view(id).tapped);
        g.finish_cleanup();
        assert_eq!(stats(&g, id), base);
    }
}

#[test]
fn wurmlet_checks_three_artifacts_and_first_resolved_trigger() {
    let p = Player::P0;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Teething Wurmlet", Zone::Battlefield);
    let mut last = 0;
    for n in 1..=3 {
        last = enter(&mut g, p, "Goldvein Pick");
        settle(&mut g);
        assert_eq!(g.object_view(id).counters.plus_one, 1);
        assert_eq!(g.state.players[p.index()].life, 20 + n);
        assert_eq!(
            g.object_view(id).keywords.contains(Keywords::DEATHTOUCH),
            n == 3
        );
    }
    g.move_object(last, Zone::Graveyard);
    assert!(!g.object_view(id).keywords.contains(Keywords::DEATHTOUCH));
}

#[test]
fn mite_sacrifices_to_exile_a_noncreature_and_gains_life() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mite = put(&mut g, p, "Haywire Mite", Zone::Battlefield);
    let legal = put(&mut g, p.other(), "Candy Trail", Zone::Battlefield);
    let illegal = put(&mut g, p.other(), "Gingerbrute", Zone::Battlefield);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: mite,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(illegal),
        },
    );
    select(&mut g, Target::Card(legal));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(mite).zone, Zone::Graveyard);
    assert_eq!(g.object_view(legal).zone, Zone::Exile);
    assert_eq!(g.state.players[p.index()].life, 22);
}

#[test]
fn hajar_harbin_and_tactician_limit_their_creature_groups() {
    let p = Player::P0;
    let mut g = scenario(p);
    let hajar = put(&mut g, p, "Hajar, Loyal Bodyguard", Zone::Battlefield);
    let harbin = put(&mut g, p, "Harbin, Vanguard Aviator", Zone::Battlefield);
    let lord = put(&mut g, p, "Yotian Tactician", Zone::Battlefield);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&g, harbin), (4, 3));
    activate(&mut g, hajar, 0, None);
    settle(&mut g);
    assert_eq!(g.object_view(hajar).zone, Zone::Graveyard);
    assert!(
        g.object_view(harbin)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    assert!(
        !g.object_view(lord)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    let soldiers =
        g.create_token_batch_capture(p, Card::from_catalogue_id(6973), 5, false, None, true);
    for id in &soldiers {
        g.state.objects[id.card as usize].summoning_sick = false;
        assert_eq!(stats(&g, id.card), (2, 2));
    }
    for _ in 0..4 {
        if g.state.pending == Pending::Attackers {
            break;
        }
        act(&mut g, Action::Pass);
    }
    for id in soldiers {
        act(&mut g, Action::Attack { card: id.card });
    }
    act(&mut g, Action::FinishAttackers);
    settle(&mut g);
    assert_eq!(stats(&g, bear), (3, 3));
    assert!(g.object_view(bear).keywords.contains(Keywords::FLYING));
}

#[test]
fn hero_returns_a_small_artifact_and_boosts_only_small_creatures() {
    let p = Player::P0;
    let mut g = scenario(p);
    let small = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let large = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let artifact = put(&mut g, p, "Goldvein Pick", Zone::Graveyard);
    let excluded = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    enter(&mut g, p, "Hero of the Dunes");
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(excluded),
        },
    );
    select(&mut g, Target::Card(artifact));
    settle(&mut g);
    assert_eq!(g.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(stats(&g, small), (3, 2));
    assert_eq!(stats(&g, large), (3, 3));
}

#[test]
fn tawnos_and_urza_create_distinct_copiable_artifacts() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Tawnos, the Toymaker", Zone::Battlefield);
    let bird = put(&mut g, p, "Healer's Hawk", Zone::Hand);
    cast(&mut g, bird, None);
    passes(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    let copy = g
        .observe(p)
        .objects
        .into_iter()
        .find(|o| {
            o.zone == Zone::Battlefield
                && o.card == Card::from_name("Healer's Hawk").unwrap()
                && o.is_token()
        })
        .unwrap();
    assert_eq!(copy.kinds & 17, 17);
    let urza = put(&mut g, p, "Urza, Prince of Kroog", Zone::Battlefield);
    let pick = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
    activate(&mut g, urza, 0, Some(Target::Card(pick)));
    settle(&mut g);
    let soldier = g
        .observe(p)
        .objects
        .into_iter()
        .find(|o| {
            o.zone == Zone::Battlefield
                && o.card == Card::from_name("Goldvein Pick").unwrap()
                && o.is_token()
        })
        .unwrap();
    assert!(soldier.has_subtype("Soldier") && soldier.has_subtype("Equipment"));
    assert_eq!(stats(&g, soldier.id), (3, 3));
    assert_eq!(
        g.copiable_recipe(g.object_ref(soldier.id)).exceptions.base,
        Some((1, 1))
    );
}

#[test]
fn avenger_chooses_keywords_only_as_the_ability_resolves() {
    let p = Player::P0;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Argivian Avenger", Zone::Battlefield);
    activate(&mut g, id, 0, None);
    assert_eq!(stats(&g, id), (5, 5));
    passes(&mut g);
    for (index, keyword) in [
        Keywords::FLYING,
        Keywords::VIGILANCE,
        Keywords::DEATHTOUCH,
        Keywords::HASTE,
    ]
    .into_iter()
    .enumerate()
    {
        let mut b = g.clone();
        act(
            &mut b,
            Action::ChooseKeyword {
                index: index as u16,
            },
        );
        settle(&mut b);
        assert_eq!(stats(&b, id), (4, 4));
        assert!(b.object_view(id).keywords.contains(keyword));
    }
}

#[test]
fn leveler_destroys_and_uses_the_targets_controller() {
    let p = Player::P0;
    let mut g = scenario(p);
    let artifact = put(&mut g, p.other(), "Goldvein Pick", Zone::Battlefield);
    let leveler = put(&mut g, p, "Cityscape Leveler", Zone::Hand);
    cast(&mut g, leveler, None);
    let mut skip = g.clone();
    act(&mut skip, Action::FinishTargets);
    settle(&mut skip);
    assert_eq!(skip.object_view(artifact).zone, Zone::Battlefield);
    select(&mut g, Target::Card(artifact));
    settle(&mut g);
    assert_eq!(g.object_view(artifact).zone, Zone::Graveyard);
    let token = g
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.card == Card::from_catalogue_id(6972))
        .unwrap();
    assert_eq!(token.controller, p.other());
    assert!(token.tapped);
    assert!(g.object_view(leveler).keywords.contains(Keywords::TRAMPLE));
}

#[test]
fn coffin_protects_its_controller_after_exiling_itself() {
    let p = Player::P0;
    let mut g = scenario(p);
    let id = put(&mut g, p, "The Stasis Coffin", Zone::Battlefield);
    activate(&mut g, id, 0, None);
    assert_eq!(g.object_view(id).zone, Zone::Exile);
    settle(&mut g);
    assert!(g.player_protected_from_everything(p));
    assert!(!g.player_protected_from_everything(p.other()));
}

#[test]
fn exemplar_and_champion_use_actual_colored_payments() {
    let p = Player::P0;
    for (name, x, payment, entry, target_count) in [
        ("Steel Exemplar", None, [0, 0, 0, 0, 5, 0], 2, 0),
        ("Steel Exemplar", None, [3, 0, 0, 0, 2, 0], 0, 0),
        ("Clay Champion", Some(0), [2, 0, 0, 0, 2, 0], 3, 1),
        ("Clay Champion", Some(4), [4, 0, 0, 0, 4, 0], 6, 2),
    ] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = payment;
        let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let id = put(&mut g, p, name, Zone::Hand);
        if let Some(value) = x {
            act(&mut g, Action::AnnounceCast { card: id });
            reject(&mut g, Action::PayCosts { payment });
            act(&mut g, Action::ChooseX { value });
            act(&mut g, Action::PayCosts { payment });
            assert_eq!(g.state.stack[0].mana_value(), 4 + u64::from(value));
        } else {
            cast(&mut g, id, None);
        }
        passes(&mut g);
        if name == "Clay Champion" {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
            select(&mut g, Target::Card(bear));
        }
        settle(&mut g);
        assert_eq!(g.object_view(id).counters.plus_one, entry);
        assert_eq!(g.object_view(bear).counters.plus_one, target_count);
    }
}

#[test]
fn cave_guard_and_supply_drop_pay_their_own_costs() {
    let p = Player::P0;
    let mut g = scenario(p);
    let guard = put(&mut g, p, "Su-Chi Cave Guard", Zone::Battlefield);
    assert!(g.object_view(guard).keywords.contains(Keywords::VIGILANCE));
    let drop = enter(&mut g, p, "Supply Drop");
    select(&mut g, Target::Card(guard));
    settle(&mut g);
    assert_eq!(stats(&g, guard), (10, 10));
    assert!(g.object_view(drop).keywords.contains(Keywords::FLASH));
    activate(&mut g, drop, 0, None);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
    assert_eq!(g.object_view(drop).zone, Zone::Graveyard);
    g.state.players[p.index()].mana = [0; 6];
    g.move_object(guard, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert!(
        g.observe(p)
            .mana_lots
            .iter()
            .any(|lot| lot.player == p && lot.retention == ManaRetention::Turn)
    );
}

#[test]
fn matrix_checks_equal_stats_and_optional_generic_payment() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Symmetry Matrix", Zone::Battlefield);
    enter(&mut g, p, "Goblin Piker");
    settle(&mut g);
    assert_eq!(g.hand_count(p), 0);
    enter(&mut g, p, "Grizzly Bears");
    passes(&mut g);
    let mut skip = g.clone();
    act(&mut skip, Action::DeclineResolutionMana);
    settle(&mut skip);
    assert_eq!(skip.hand_count(p), 0);
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
}

#[test]
fn spider_gives_both_players_powerstones_and_can_reveal_an_artifact() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spider = enter(&mut g, p, "Thran Spider");
    select(&mut g, Target::Player(p.other()));
    settle(&mut g);
    for owner in [p, p.other()] {
        assert!(
            g.observe(p)
                .objects
                .into_iter()
                .any(|o| o.card == Card::from_catalogue_id(6972)
                    && o.controller == owner
                    && o.tapped)
        );
    }
    let card = put(&mut g, p, "Goldvein Pick", Zone::Library);
    activate(&mut g, spider, 0, None);
    passes(&mut g);
    assert!(g.observe(p.other()).library_selection.is_none());
    act(&mut g, Action::SelectLibrary { card });
    act(&mut g, Action::FinishLibrarySelection);
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Hand);
}

#[test]
fn the_stone_brain_names_after_resolution_and_counts_hand_results() {
    let player = Player::P1;
    let owner = player.other();
    let mut game = scenario(player);
    let land = [
        Zone::Hand,
        Zone::Library,
        Zone::Graveyard,
        Zone::Hand,
        Zone::Hand,
    ]
    .map(|zone| spawn(&mut game, owner, Card::Plains, zone));
    let spell = put(&mut game, player, "The Stone Brain", Zone::Battlefield);
    activate(&mut game, spell, 0, Some(Target::Player(owner)));
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(CardName::from_name("Plains").unwrap()),
        },
    );
    assert!(
        game.observe(player)
            .effect_choice
            .unwrap()
            .inspected_cards
            .is_some()
    );
    assert!(game.observe(owner).effect_choice.is_none());
    for id in &land[..3] {
        let object = game.object_ref(*id);
        act(&mut game, Action::SelectResolutionExile { object });
    }
    let saved = game.snapshot();
    let fourth = Action::SelectResolutionExile {
        object: game.object_ref(land[3]),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &fourth)
        .unwrap();
    let mut branch = game.clone();
    branch
        .apply_index(player, branch.revision(), index)
        .unwrap();
    act(&mut game, fourth);
    assert_eq!(game.snapshot(), branch.snapshot());
    assert_eq!(game.state.players[owner.index()].cards_drawn_this_turn, 2);
    assert!(
        land[..4]
            .iter()
            .all(|id| game.object_view(*id).zone == Zone::Exile)
    );
    assert_eq!(game.object_view(land[4]).zone, Zone::Hand);

    branch.restore(&saved).unwrap();
    act(&mut branch, Action::FinishSearch);
    assert_eq!(branch.state.players[owner.index()].cards_drawn_this_turn, 1);
    assert_eq!(branch.object_view(land[3]).zone, Zone::Hand);
    assert_eq!(game.object_view(land[3]).zone, Zone::Exile);
}

#[test]
fn kayla_returns_one_of_each_discarded_mana_value() {
    let player = Player::P1;
    for exile in [false, true] {
        let mut game = scenario(player);
        if exile {
            put(
                &mut game,
                player.other(),
                "Leyline of the Void",
                Zone::Battlefield,
            );
        }
        let zone = if exile { Zone::Exile } else { Zone::Graveyard };
        let existing = put(&mut game, player, "Grizzly Bears", zone);
        let artifact = put(&mut game, player, "Goblin Firebomb", Zone::Hand);
        let two = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let duplicate = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let three = put(&mut game, player, "Elvish Archdruid", Zone::Hand);
        let instant = put(&mut game, player, "Shock", Zone::Hand);
        let land = spawn(&mut game, player, Card::Plains, Zone::Hand);
        let spell = put(
            &mut game,
            player,
            "Queen Kayla bin-Kroog",
            Zone::Battlefield,
        );
        activate(&mut game, spell, 0, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        for card in [land, three, instant, duplicate, artifact, two] {
            act(&mut game, Action::Discard { card });
        }
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 6);
        for id in [artifact, two, duplicate, three, instant, land] {
            assert_eq!(game.object_view(id).zone, zone);
        }
        let select = |game: &Game, id| Action::ChooseEffectObject {
            object: game.object_ref(id),
        };
        for id in [existing, instant, land] {
            let invalid = select(&game, id);
            reject(&mut game, invalid);
        }
        let mut decline = game.clone();
        act(&mut decline, Action::FinishEffectChoice);
        settle(&mut decline);
        assert_eq!(decline.object_view(artifact).zone, zone);
        for id in [artifact, two] {
            let action = select(&game, id);
            act(&mut game, action);
        }
        let invalid = select(&game, duplicate);
        reject(&mut game, invalid);
        assert_eq!(game.object_view(artifact).zone, zone);
        let action = select(&game, three);
        act(&mut game, action);
        act(&mut game, Action::FinishEffectChoice);
        settle(&mut game);
        for id in [artifact, two, three] {
            assert_eq!(game.object_view(id).zone, Zone::Battlefield);
        }
        assert_eq!(game.object_view(duplicate).zone, zone);
        assert_eq!(game.object_view(existing).zone, zone);
    }
}

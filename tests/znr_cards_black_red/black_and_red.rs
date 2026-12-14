use super::blue::{keyword, kicked, pass_pair, tap_land, until};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn zone(g: &Game, card: CardId) -> Zone {
    g.object_view(card).zone
}

fn activate(g: &mut Game, card: CardId) {
    act(
        g,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
}

#[test]
fn mind_carver_attaches_then_changes_bonus_and_equips_for_two_and_black() {
    let mut g = scenario(P);
    let carver = put(&mut g, P, "Mind Carver", Zone::Hand);
    let first = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    for _ in 0..7 {
        put(&mut g, Q, "Forest", Zone::Graveyard);
    }
    cast(&mut g, carver, None);
    pass_pair(&mut g);
    reject(&mut g, target(enemy));
    act(&mut g, target(first));
    settle(&mut g);
    assert_eq!(stats(&g, first), (3, 2));
    let eighth = put(&mut g, Q, "Island", Zone::Graveyard);
    assert_eq!(stats(&g, first), (5, 3));

    g.state.players[P.index()].mana = [0, 0, 1, 0, 0, 2];
    activate(&mut g, carver);
    act(&mut g, target(second));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(stats(&g, first), (2, 2));
    assert_eq!(stats(&g, second), (6, 4));
    g.move_object(eighth, Zone::Exile);
    assert_eq!(stats(&g, second), (4, 3));
}

#[test]
fn mind_drain_discards_two_then_mills_and_adjusts_the_two_players_life() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Mind Drain", Zone::Hand);
    let hand = ["Plains", "Island", "Swamp"].map(|name| put(&mut g, Q, name, Zone::Hand));
    let top = put(&mut g, Q, "Mountain", Zone::Library);
    cast(&mut g, spell, Some(Target::Player(Q)));
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(Q));
    for card in &hand[..2] {
        act(&mut g, Action::Discard { card: *card });
    }
    settle(&mut g);
    for card in [hand[0], hand[1], top] {
        assert_eq!(zone(&g, card), Zone::Graveyard);
    }
    assert_eq!(zone(&g, hand[2]), Zone::Hand);
    assert_eq!(g.state.players[P.index()].life, 21);
    assert_eq!(g.state.players[Q.index()].life, 19);
}

#[test]
fn nighthawk_counts_opposing_card_types_once_and_skitter_sneak_uses_the_eighth_card() {
    let mut g = scenario(P);
    let night = put(&mut g, P, "Nighthawk Scavenger", Zone::Battlefield);
    let sneak = put(&mut g, P, "Nimana Skitter-Sneak", Zone::Battlefield);
    let flying_touch_life = Keywords::FLYING
        .union(Keywords::DEATHTOUCH)
        .union(Keywords::LIFELINK);
    assert!(keyword(&g, night, flying_touch_life));
    assert_eq!(stats(&g, night), (1, 3));
    put(&mut g, P, "Hill Giant", Zone::Graveyard);
    for name in [
        "Forest",
        "Plains",
        "Gingerbrute",
        "Forest",
        "Mountain",
        "Island",
        "Swamp",
    ] {
        put(&mut g, Q, name, Zone::Graveyard);
    }
    assert_eq!(stats(&g, night), (4, 3));
    assert_eq!(stats(&g, sneak), (3, 4));
    assert!(!keyword(&g, sneak, Keywords::MENACE));
    let eighth = put(&mut g, Q, "Shock", Zone::Graveyard);
    assert_eq!(stats(&g, night), (5, 3));
    assert_eq!(stats(&g, sneak), (4, 4));
    assert!(keyword(&g, sneak, Keywords::MENACE));
    g.move_object(eighth, Zone::Exile);
    assert_eq!(stats(&g, sneak), (3, 4));
    assert!(!keyword(&g, sneak, Keywords::MENACE));
}

#[test]
fn skydancer_flashes_on_the_opponents_turn_and_mills_only_the_target_opponent() {
    let mut g = scenario(Q);
    act(&mut g, Action::Pass);
    let dancer = put(&mut g, P, "Nimana Skydancer", Zone::Hand);
    cast(&mut g, dancer, None);
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].library.len(), 8);
    assert_eq!(g.state.players[Q.index()].library.len(), 6);
    assert!(keyword(&g, dancer, Keywords::FLYING));
}

#[test]
fn hunger_protects_either_own_recipient_and_draws_only_for_a_plus_one_counter() {
    for kind in [CounterKind::Charge, CounterKind::PlusOne] {
        let mut g = scenario(P);
        let hunger = put(&mut g, P, "Oblivion's Hunger", Zone::Hand);
        let creature = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        g.add_counter(creature, kind, 1);
        act(&mut g, Action::AnnounceCast { card: hunger });
        reject(&mut g, target(enemy));
        act(&mut g, target(creature));
        pay(&mut g);
        settle(&mut g);
        assert!(keyword(&g, creature, Keywords::INDESTRUCTIBLE));
        assert_eq!(
            g.state.players[P.index()].cards_drawn_this_turn,
            if kind == CounterKind::PlusOne { 1 } else { 0 }
        );
    }
}

#[test]
fn predation_reveals_the_opponents_hand_and_only_accepts_mana_value_three_or_more() {
    let mut g = scenario(P);
    let front = put(&mut g, P, "Pelakka Predation", Zone::Hand);
    let mut land = g.clone();
    act(&mut land, Action::PlayLandBack { card: front });
    assert_eq!(land.object_view(front).card.name(), "Pelakka Caverns");
    assert!(land.object_view(front).tapped);
    land.state.objects[front as usize].tapped = false;
    tap_land(&mut land, front, 2);

    let low = put(&mut g, Q, "Grizzly Bears", Zone::Hand);
    let valid = put(&mut g, Q, "Mistwalker", Zone::Hand);
    cast(&mut g, front, Some(Target::Player(Q)));
    pass_pair(&mut g);
    let choose_card = |g: &Game, card| Action::ChooseHandCard {
        object: Some(g.object_ref(card)),
    };
    let bad = choose_card(&g, low);
    reject(&mut g, bad);
    let selected = choose_card(&g, valid);
    act(&mut g, selected);
    settle(&mut g);
    assert_eq!(zone(&g, low), Zone::Hand);
    assert_eq!(zone(&g, valid), Zone::Graveyard);
}

#[test]
fn scion_gets_one_counter_per_own_positive_gain_and_zof_drains_four() {
    let mut g = scenario(P);
    let scion = put(&mut g, P, "Scion of the Swarm", Zone::Battlefield);
    let zof = put(&mut g, P, "Zof Consumption", Zone::Hand);
    let enemy_gain = put(&mut g, Q, "Revitalize", Zone::Hand);
    let mut land = g.clone();
    act(&mut land, Action::PlayLandBack { card: zof });
    assert_eq!(land.object_view(zof).card.name(), "Zof Bloodbog");
    assert!(land.object_view(zof).tapped);
    land.state.objects[zof as usize].tapped = false;
    tap_land(&mut land, zof, 2);

    cast(&mut g, zof, None);
    act(&mut g, Action::Pass);
    cast(&mut g, enemy_gain, None);
    pass_pair(&mut g);
    assert_eq!(g.counter_count(scion, CounterKind::PlusOne), 0);
    settle(&mut g);
    assert_eq!(g.counter_count(scion, CounterKind::PlusOne), 1);
    assert_eq!(g.state.players[P.index()].life, 24);
    assert_eq!(g.state.players[Q.index()].life, 19);
    assert!(keyword(&g, scion, Keywords::FLYING));

    let heal = put(&mut g, P, "Revitalize", Zone::Hand);
    cast(&mut g, heal, None);
    settle(&mut g);
    assert_eq!(g.counter_count(scion, CounterKind::PlusOne), 2);
}

#[test]
fn scourge_halves_odd_life_totals_on_kicked_cast_even_if_the_creature_is_countered() {
    let mut g = scenario(P);
    let scourge = put(&mut g, P, "Scourge of the Skyclaves", Zone::Hand);
    g.state.players[P.index()].life = 19;
    g.state.players[Q.index()].life = 17;
    let mut plain = g.clone();
    kicked(&mut plain, scourge, false, None);
    settle(&mut plain);
    assert_eq!(stats(&plain, scourge), (1, 1));
    assert_eq!(plain.state.players[P.index()].life, 19);
    assert_eq!(plain.state.players[Q.index()].life, 17);

    kicked(&mut g, scourge, true, None);
    let mut live = g.clone();
    settle(&mut live);
    assert_eq!(stats(&live, scourge), (11, 11));
    act(&mut g, Action::Pass);
    let negate = put(&mut g, Q, "Counterspell", Zone::Hand);
    cast(&mut g, negate, Some(Target::Spell(scourge)));
    settle(&mut g);
    assert_eq!(zone(&g, scourge), Zone::Graveyard);
    assert_eq!(g.state.players[P.index()].life, 9);
    assert_eq!(g.state.players[Q.index()].life, 8);
}

#[test]
fn shadow_stinger_taps_a_different_rogue_and_mills_its_combat_recipient() {
    let mut g = scenario(P);
    let stinger = put(&mut g, P, "Shadow Stinger", Zone::Battlefield);
    let rogue = put(&mut g, P, "Brinebarrow Intruder", Zone::Battlefield);
    activate(&mut g, stinger);
    let own = g.object_ref(stinger);
    reject(&mut g, Action::ChooseAdditionalCost { object: own });
    let other = g.object_ref(rogue);
    act(&mut g, Action::ChooseAdditionalCost { object: other });
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(rogue).tapped);
    assert!(keyword(&g, stinger, Keywords::DEATHTOUCH));
    until(&mut g, |g| matches!(g.state.pending, Pending::Attackers));
    act(&mut g, Action::Attack { card: stinger });
    act(&mut g, Action::FinishAttackers);
    until(&mut g, |g| matches!(g.state.pending, Pending::Blockers));
    act(&mut g, Action::FinishBlockers);
    until(&mut g, |g| g.state.players[Q.index()].library.len() == 5);
    assert_eq!(g.state.players[P.index()].library.len(), 8);
    assert_eq!(g.state.players[Q.index()].life, 19);
}

#[test]
fn verdict_exiles_only_small_creatures_and_planeswalkers_in_all_three_zones() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Shadows' Verdict", Zone::Hand);
    let own_creature = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let small_walker = put(&mut g, Q, "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(small_walker, CounterKind::Loyalty, 3);
    let own_grave = put(&mut g, P, "Liliana of the Veil", Zone::Graveyard);
    let enemy_grave = put(&mut g, Q, "Mistwalker", Zone::Graveyard);
    let costly = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let noncreature = put(&mut g, Q, "Spare Dagger", Zone::Graveyard);
    cast(&mut g, spell, None);
    settle(&mut g);
    for card in [own_creature, small_walker, own_grave, enemy_grave] {
        assert_eq!(zone(&g, card), Zone::Exile);
    }
    assert_eq!(zone(&g, costly), Zone::Battlefield);
    assert_eq!(zone(&g, noncreature), Zone::Graveyard);
    assert_eq!(zone(&g, spell), Zone::Graveyard);
}

#[test]
fn shade_cast_permission_is_for_the_exact_card_in_the_current_own_turn() {
    let mut g = scenario(P);
    let shade = put(&mut g, P, "Skyclave Shade", Zone::Graveyard);
    let late = put(&mut g, P, "Skyclave Shade", Zone::Hand);
    let enemy = put(&mut g, Q, "Skyclave Shade", Zone::Graveyard);
    let land = put(&mut g, P, "Forest", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: shade });
    act(&mut g, Action::PlayLand { card: land });
    g.move_object(late, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.observe(P).graveyard_cast_permissions.len(), 1);
    assert!(g.observe(Q).graveyard_cast_permissions.is_empty());
    for card in [late, enemy] {
        reject(&mut g, Action::AnnounceCast { card });
    }
    let mut miss = g.clone();
    miss.move_object(shade, Zone::Exile);
    miss.move_object(shade, Zone::Graveyard);
    reject(&mut miss, Action::AnnounceCast { card: shade });
    kicked(&mut g, shade, true, None);
    settle(&mut g);
    assert_eq!(stats(&g, shade), (5, 3));
    assert!(keyword(&g, shade, Keywords::CANT_BLOCK));
}

#[test]
fn shadowcat_sacrifices_another_creature_and_observes_only_own_plus_one_deaths() {
    let mut g = scenario(P);
    let cat = put(&mut g, P, "Skyclave Shadowcat", Zone::Battlefield);
    let other = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    g.add_counter(other, CounterKind::PlusOne, 1);
    g.add_counter(enemy, CounterKind::PlusOne, 1);
    activate(&mut g, cat);
    for card in [cat, enemy] {
        let object = g.object_ref(card);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let chosen = g.object_ref(other);
    act(&mut g, Action::ChooseAdditionalCost { object: chosen });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(zone(&g, other), Zone::Graveyard);
    assert_eq!(g.counter_count(cat, CounterKind::PlusOne), 1);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
    let kill = put(&mut g, P, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(enemy)));
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
    let self_kill = put(&mut g, P, "Murder", Zone::Hand);
    cast(&mut g, self_kill, Some(Target::Card(cat)));
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2);
}

#[test]
fn soul_shatter_lets_the_opponent_choose_among_tied_creatures_and_walkers() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Soul Shatter", Zone::Hand);
    let own = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let small = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let walker = put(&mut g, Q, "Karn, Living Legacy", Zone::Battlefield);
    let artifact = put(&mut g, Q, "The Deck of Many Things", Zone::Battlefield);
    put(&mut g, Q, "Crystal Barricade", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    cast(&mut g, spell, None);
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(Q));
    let choices = g
        .legal_actions()
        .iter()
        .filter_map(|action| match action {
            Action::ChooseEffectObject { object } | Action::Sacrifice { object } => {
                Some(object.card)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(choices.len(), 2);
    assert!(choices.contains(&giant) && choices.contains(&walker));
    let reference = g.object_ref(walker);
    choose(&mut g, |action| {
        matches!(action,
            Action::ChooseEffectObject { object } | Action::Sacrifice { object } if *object == reference
        )
    });
    settle(&mut g);
    assert_eq!(zone(&g, walker), Zone::Graveyard);
    for card in [own, small, giant, artifact] {
        assert_eq!(zone(&g, card), Zone::Battlefield);
    }
}

#[test]
fn subtle_strike_can_select_either_mode_or_both_with_independent_targets() {
    for (mode, expected_enemy, expected_own) in [
        (0, (1, 1), (2, 2)),
        (1, (2, 2), (3, 3)),
        (2, (1, 1), (3, 3)),
    ] {
        let mut g = scenario(P);
        let strike = put(&mut g, P, "Subtle Strike", Zone::Hand);
        let enemy = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let own = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        act(&mut g, Action::AnnounceCast { card: strike });
        act(&mut g, Action::ChooseMode { mode });
        if mode != 1 {
            act(&mut g, target(enemy));
        }
        if mode != 0 {
            act(&mut g, target(own));
        }
        pay(&mut g);
        settle(&mut g);
        assert_eq!(stats(&g, enemy), expected_enemy);
        assert_eq!(stats(&g, own), expected_own);
        assert_eq!(
            g.counter_count(own, CounterKind::PlusOne),
            u64::from(mode != 0)
        );
    }
}

#[test]
fn taborax_grows_from_nontoken_death_and_offers_a_draw_only_for_the_cleric() {
    let mut g = scenario(P);
    let taborax = put(&mut g, P, "Taborax, Hope's Demise", Zone::Battlefield);
    let cleric = put(&mut g, P, "Dawnbringer Cleric", Zone::Battlefield);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let token = spawn(&mut g, P, Card::DrakeToken, Zone::Battlefield);
    g.add_counter(taborax, CounterKind::PlusOne, 3);
    for card in [token, bear] {
        let kill = put(&mut g, P, "Murder", Zone::Hand);
        cast(&mut g, kill, Some(Target::Card(card)));
        settle(&mut g);
    }
    assert_eq!(g.counter_count(taborax, CounterKind::PlusOne), 4);
    assert!(keyword(&g, taborax, Keywords::FLYING));
    assert!(!keyword(&g, taborax, Keywords::LIFELINK));
    let remove = put(&mut g, P, "Murder", Zone::Hand);
    cast(&mut g, remove, Some(Target::Card(cleric)));
    let yes = Action::ChooseOptional { accept: true };
    until(&mut g, |g| g.legal_actions().contains(&yes));
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.state.players[P.index()].cards_drawn_this_turn, 0);
    assert_eq!(decline.state.players[P.index()].life, 20);
    act(&mut g, yes);
    settle(&mut g);
    assert_eq!(g.counter_count(taborax, CounterKind::PlusOne), 5);
    assert!(keyword(&g, taborax, Keywords::LIFELINK));
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[P.index()].life, 19);
}

#[test]
fn thwart_reanimates_the_required_creature_and_an_optional_party_role() {
    let mut g = scenario(P);
    for role in [
        "Dawnbringer Cleric",
        "Brinebarrow Intruder",
        "Beskir Shieldmate",
        "Academy Loremaster",
    ] {
        put(&mut g, P, role, Zone::Battlefield);
    }
    let spell = put(&mut g, P, "Thwart the Grave", Zone::Hand);
    let creature = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let role = put(&mut g, P, "Dawnbringer Cleric", Zone::Graveyard);
    let other = put(&mut g, Q, "Dawnbringer Cleric", Zone::Graveyard);
    g.state.players[P.index()].mana = [0, 0, 2, 0, 0, 0];
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, Action::FinishTargets);
    act(&mut g, target(creature));
    let mut one = g.clone();
    act(&mut one, Action::FinishTargets);
    pay(&mut one);
    settle(&mut one);
    assert_eq!(zone(&one, creature), Zone::Battlefield);
    assert_eq!(zone(&one, role), Zone::Graveyard);

    for illegitimate in [creature, other] {
        reject(&mut g, target(illegitimate));
    }
    act(&mut g, target(role));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(zone(&g, creature), Zone::Battlefield);
    assert_eq!(zone(&g, role), Zone::Battlefield);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn akoum_warrior_has_trample_or_plays_as_a_tapped_red_land_and_hellhound_uses_own_landfall() {
    let mut g = scenario(P);
    let warrior = put(&mut g, P, "Akoum Warrior", Zone::Hand);
    let hellhound = put(&mut g, P, "Akoum Hellhound", Zone::Battlefield);
    let mut front = g.clone();
    cast(&mut front, warrior, None);
    settle(&mut front);
    assert!(keyword(&front, warrior, Keywords::TRAMPLE));
    assert_eq!(stats(&front, warrior), (4, 5));
    assert_eq!(stats(&front, hellhound), (0, 1));

    act(&mut g, Action::PlayLandBack { card: warrior });
    settle(&mut g);
    assert_eq!(g.object_view(warrior).card.name(), "Akoum Teeth");
    assert!(g.object_view(warrior).tapped);
    g.state.objects[warrior as usize].tapped = false;
    tap_land(&mut g, warrior, 3);
    assert_eq!(stats(&g, hellhound), (2, 3));

    let mut opposing = scenario(Q);
    let hellhound = put(&mut opposing, P, "Akoum Hellhound", Zone::Battlefield);
    let forest = put(&mut opposing, Q, "Forest", Zone::Hand);
    act(&mut opposing, Action::PlayLand { card: forest });
    settle(&mut opposing);
    assert_eq!(stats(&opposing, hellhound), (0, 1));
}

#[test]
fn electromancer_generates_red_for_the_maximum_distinct_roles_including_itself() {
    let mut g = scenario(P);
    let wizard = put(&mut g, P, "Ardent Electromancer", Zone::Hand);
    for role in [
        "Dawnbringer Cleric",
        "Brinebarrow Intruder",
        "Beskir Shieldmate",
        "Beskir Shieldmate",
    ] {
        put(&mut g, P, role, Zone::Battlefield);
    }
    g.state.players[P.index()].mana = [0, 0, 0, 1, 0, 2];
    cast(&mut g, wizard, None);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0, 0, 0, 4, 0, 0]);
}

#[test]
fn cinderclasm_deals_one_batch_to_all_creatures_and_only_kicker_increases_it() {
    for paid in [false, true] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, "Cinderclasm", Zone::Hand);
        let own = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let opposing = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let walker = put(&mut g, Q, "Liliana of the Veil", Zone::Battlefield);
        g.add_counter(walker, CounterKind::Loyalty, 3);
        kicked(&mut g, spell, paid, None);
        settle(&mut g);
        for creature in [own, opposing] {
            assert_eq!(
                zone(&g, creature),
                if paid {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
            if !paid {
                assert_eq!(g.object_view(creature).damage, 1);
            }
        }
        assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 3);
        assert_eq!(g.state.players[Q.index()].life, 20);
    }
}

#[test]
fn wildfire_gives_only_the_lands_controller_a_tapped_basic_search_then_draws_for_its_caster() {
    let mut g = scenario(P);
    let wildfire = put(&mut g, P, "Cleansing Wildfire", Zone::Hand);
    let land = put(&mut g, Q, "Island", Zone::Battlefield);
    let basic = put(&mut g, Q, "Plains", Zone::Library);
    let nonbasic = put(&mut g, Q, "Wooded Ridgeline", Zone::Library);
    cast(&mut g, wildfire, Some(Target::Card(land)));
    pass_pair(&mut g);
    assert_eq!(zone(&g, land), Zone::Graveyard);
    assert_eq!(g.actor(), Some(Q));
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(zone(&decline, basic), Zone::Library);
    assert_eq!(decline.state.players[P.index()].cards_drawn_this_turn, 1);

    act(&mut g, Action::ChooseOptional { accept: true });
    reject(&mut g, Action::ChooseSearch { card: nonbasic });
    act(&mut g, Action::ChooseSearch { card: basic });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_eq!(zone(&g, basic), Zone::Battlefield);
    assert_eq!(g.object_view(basic).controller, Q);
    assert!(g.object_view(basic).tapped);
    assert_eq!(g.state.players[Q.index()].cards_drawn_this_turn, 0);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
}

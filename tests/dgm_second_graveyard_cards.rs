//! Paid sacrifices, graveyard targets, power at departure and spell resolution.
use crate::{
    activation,
    flows::{advance, attack},
    forks::branch,
    passes,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{
    cards::{CounterKind, Keywords},
    engine::*,
};

fn sacrifice(g: &mut Game, card: CardId) {
    let object = g.object_ref(card);
    branch(g, Action::ChooseAdditionalCost { object });
    pay(g);
    assert_eq!(g.object_view(card).zone, Graveyard);
}

#[test]
fn maw_can_sacrifice_itself_and_each_resolution_fixes_a_different_army() {
    let mut g = scenario(P);
    let maw = put(&mut g, P, "Maw of the Obzedat", Battlefield);
    let cost = put(&mut g, P, "Bear Cub", Battlefield);
    let survivor = put(&mut g, P, "Bear Cub", Battlefield);
    let rival = put(&mut g, Q, "Bear Cub", Battlefield);
    act(&mut g, activation(maw, 0));
    let object = g.object_ref(rival);
    reject(&mut g, Action::ChooseAdditionalCost { object });
    sacrifice(&mut g, cost);
    assert_eq!(stats(&g, survivor), (2, 2));
    settle(&mut g);
    assert_eq!(stats(&g, maw), (4, 4));
    act(&mut g, activation(maw, 0));
    sacrifice(&mut g, maw);
    let newcomer = put(&mut g, P, "Bear Cub", Battlefield);
    settle(&mut g);
    assert_eq!(stats(&g, survivor), (4, 4));
    assert_eq!(stats(&g, newcomer), (3, 3));
    assert_eq!(stats(&g, rival), (2, 2));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.active == Q);
    assert_eq!(stats(&g, survivor), (2, 2));
    assert_eq!(stats(&g, newcomer), (2, 2));
}

#[test]
fn mirko_reveals_the_defenders_library_through_the_fourth_land() {
    let mut g = scenario(P);
    let mirko = put(&mut g, P, "Mirko Vosk, Mind Drinker", Battlefield);
    assert!(g.keywords(mirko).contains(Keywords::FLYING));
    let old = g.state.players[1].library.clone();
    let names = ["Island", "Shock", "Swamp", "Forest", "Bear Cub", "Plains"];
    let cards: Vec<_> = names
        .iter()
        .rev()
        .map(|name| put(&mut g, Q, name, Library))
        .collect();
    attack(&mut g, mirko);
    advance(&mut g, |g| !g.state.stack.is_empty());
    assert_eq!(g.state.players[1].life, 18);
    assert!(g.state.stack[0].targets.is_empty());
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    for viewer in [P, Q] {
        assert_eq!(
            g.observe(viewer)
                .zone_reveals
                .iter()
                .map(|r| r.card.name())
                .collect::<Vec<_>>(),
            names
        );
    }
    assert_eq!(g.state.players[1].library, old);
    assert!(cards.iter().all(|&id| g.object_view(id).zone == Graveyard));
    assert_eq!(g.library_card_count(P), 8);
}

#[test]
fn morgue_burst_checks_both_targets_and_deals_only_the_power_actually_returned() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Morgue Burst", Hand);
    let donor = put(&mut g, P, "Tarmogoyf", Graveyard);
    let land = put(&mut g, P, "Forest", Graveyard);
    let enemy = put(&mut g, Q, "Colossal Dreadmaw", Battlefield);
    let wrong = put(&mut g, Q, "Bear Cub", Graveyard);
    act(&mut g, Action::AnnounceCast { card: spell });
    for id in [land, wrong, enemy] {
        reject(&mut g, target_card(id));
    }
    branch(&mut g, target_card(donor));
    reject(&mut g, Action::FinishTargets);
    act(&mut g, target_card(enemy));
    pay(&mut g);
    let mut denied = g.clone();
    with_prevented_zone_move(denied.object_ref(donor), || settle(&mut denied));
    assert_eq!(denied.object_view(donor).zone, Graveyard);
    assert_eq!(denied.object_view(enemy).damage, 0);

    for stale in [enemy, donor] {
        let mut child = g.clone();
        let zone = child.object_view(stale).zone;
        child.move_object(stale, Exile);
        child.move_object(stale, zone);
        settle(&mut child);
        assert_eq!(
            child.object_view(donor).zone,
            if stale == donor { Graveyard } else { Hand }
        );
        assert_eq!(child.object_view(enemy).damage, 0);
    }
    assert_eq!(stats(&g, donor).0, 2);
    let response = put(&mut g, P, "Shock", Hand);
    cast(&mut g, response, Some(Target::Player(Q)));
    passes(&mut g);
    assert_eq!(stats(&g, donor).0, 3);
    settle(&mut g);
    assert_eq!(g.object_view(donor).zone, Hand);
    assert_eq!(g.object_view(enemy).damage, 3);
}

#[test]
fn aid_returns_a_land_without_a_land_play_and_attaches_an_aura_without_targeting() {
    let mut g = scenario(P);
    let aid = put(&mut g, P, "Obzedat's Aid", Hand);
    let gate = put(&mut g, P, "Orzhov Guildgate", Graveyard);
    let aura = put(&mut g, P, "Pacifism", Graveyard);
    let instant = put(&mut g, P, "Shock", Graveyard);
    let wrong = put(&mut g, Q, "Bear Cub", Graveyard);
    act(&mut g, Action::AnnounceCast { card: aid });
    for card in [instant, wrong] {
        reject(&mut g, target_card(card));
    }
    let mut land = g.clone();
    branch(&mut land, target_card(gate));
    pay(&mut land);
    settle(&mut land);
    assert!(land.on_battlefield(gate) && land.object_view(gate).tapped);
    assert!(!land.state.land_played);
    branch(&mut g, target_card(aura));
    pay(&mut g);
    let mut empty = g.clone();
    settle(&mut empty);
    assert_eq!(empty.object_view(aura).zone, Graveyard);
    let host = put(&mut g, Q, "Gladecover Scout", Battlefield);
    put(&mut g, P, "Bear Cub", Battlefield);
    passes(&mut g);
    let object = g.object_ref(host);
    branch(&mut g, Action::ChooseAuraAttachment { object });
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(object));
}

#[test]
fn rot_farm_skeleton_mills_as_a_sorcery_cost_before_it_can_return_untapped() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Rot Farm Skeleton", Graveyard);
    while g.library_card_count(P) > 4 {
        let id = g.top_library_card(P).unwrap();
        g.move_object(id, Exile);
    }
    let cards = g.state.players[0].library.clone();
    let mut short = g.clone();
    short.move_object(cards[0], Exile);
    reject(&mut short, activation(card, 0));
    let mut early = g.clone();
    early.state.step = Step::Upkeep;
    reject(&mut early, activation(card, 0));
    let payment = [0, 0, 1, 0, 1, 2];
    g.state.players[0].mana = payment;
    branch(&mut g, activation(card, 0));
    branch(&mut g, Action::PayCosts { payment });
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let costs = g.observe(P).cast_costs.unwrap();
    let clause = costs
        .clauses
        .iter()
        .position(|item| item.clause == CastCostClause::Mill(4) && !item.paid)
        .unwrap() as u16;
    reject(&mut g, Action::Pass);
    branch(&mut g, Action::ChooseCastCost { clause });
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.object_view(card).zone, Graveyard);
    assert!(cards.iter().all(|&id| g.object_view(id).zone == Graveyard));
    let mut gone = g.clone();
    gone.move_object(card, Exile);
    settle(&mut gone);
    assert_eq!(gone.object_view(card).zone, Exile);
    assert_eq!(gone.library_card_count(P), 0);
    settle(&mut g);
    assert!(g.on_battlefield(card) && !g.object_view(card).tapped);
    assert_eq!(stats(&g, card), (4, 1));
    assert!(g.keywords(card).contains(Keywords::CANT_BLOCK));
    reject(&mut g, activation(card, 0));
}

#[test]
fn varolz_grants_the_cards_own_price_and_freezes_power_before_exile() {
    let mut g = scenario(P);
    let grantor = put(&mut g, P, "Varolz, the Scar-Striped", Battlefield);
    let source = put(&mut g, P, "Tarmogoyf", Graveyard);
    let target = put(&mut g, Q, "Bear Cub", Battlefield);
    put(&mut g, Q, "Forest", Graveyard);
    let request = Action::AnnounceGraveyardGrant {
        source: g.object_ref(source),
        grantor: g.object_ref(grantor),
        ability: 0,
    };
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, request.clone());
    let payment = [0, 0, 0, 0, 1, 1];
    g.state.players[0].mana = payment;
    branch(&mut g, request);
    branch(&mut g, target_card(target));
    assert_eq!(stats(&g, source).0, 2);
    branch(&mut g, Action::PayCosts { payment });
    assert_eq!(g.object_view(source).zone, Exile);
    assert_eq!(stats(&g, source).0, 1);
    g.move_object(grantor, Hand);
    settle(&mut g);
    assert_eq!(g.counter_count(target, CounterKind::PlusOne), 2);
}

#[test]
fn putrefy_bypasses_varolz_regeneration_but_respects_shield_counters() {
    let mut g = scenario(P);
    let varolz = put(&mut g, P, "Varolz, the Scar-Striped", Battlefield);
    let cost = put(&mut g, P, "Bear Cub", Battlefield);
    let artifact = put(&mut g, Q, "Tormod's Crypt", Battlefield);
    act(&mut g, activation(varolz, 1));
    let object = g.object_ref(varolz);
    reject(&mut g, Action::ChooseAdditionalCost { object });
    sacrifice(&mut g, cost);
    settle(&mut g);
    assert_eq!(g.observe(P).regeneration_shields.len(), 1);
    let mut saved = g.clone();
    let damage = put(&mut saved, P, "Shock", Hand);
    cast(&mut saved, damage, Some(Target::Card(varolz)));
    settle(&mut saved);
    assert!(saved.on_battlefield(varolz) && saved.object_view(varolz).tapped);
    let spell = put(&mut g, P, "Putrefy", Hand);
    for (target, shield) in [(artifact, false), (varolz, false), (artifact, true)] {
        let mut play = g.clone();
        if shield {
            play.add_counter(target, CounterKind::Shield, 1);
        }
        cast(&mut play, spell, Some(Target::Card(target)));
        settle(&mut play);
        assert_eq!(
            play.object_view(target).zone,
            if shield { Battlefield } else { Graveyard }
        );
        assert_eq!(play.counter_count(target, CounterKind::Shield), 0);
    }
}

#[test]
fn warleaders_helix_gains_four_through_prevention_but_needs_a_legal_target() {
    let mut g = scenario(Q);
    let spell = put(&mut g, Q, "Warleader's Helix", Hand);
    let body = put(&mut g, P, "Colossal Dreadmaw", Battlefield);
    cast(&mut g, spell, Some(Target::Card(body)));
    let mut gone = g.clone();
    gone.move_object(body, Hand);
    settle(&mut gone);
    assert_eq!(gone.state.players[1].life, 20);
    for prevent in [false, true] {
        let mut child = g.clone();
        if prevent {
            child.add_counter(body, CounterKind::Shield, 1);
        }
        settle(&mut child);
        assert_eq!(child.state.players[1].life, 24);
        assert_eq!(child.object_view(body).damage, if prevent { 0 } else { 4 });
    }
}

#[test]
fn warped_physique_samples_the_casters_hand_once_at_resolution() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Warped Physique", Hand);
    let body = put(&mut g, Q, "Colossal Dreadmaw", Battlefield);
    put(&mut g, Q, "Forest", Hand);
    let mut zero = g.clone();
    cast(&mut zero, spell, Some(Target::Card(body)));
    settle(&mut zero);
    assert_eq!(stats(&zero, body), (6, 6));
    let draw = put(&mut g, P, "Inspiration", Hand);
    cast(&mut g, spell, Some(Target::Card(body)));
    cast(&mut g, draw, Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.hand_count(P), 2);
    assert_eq!(stats(&g, body), (8, 4));
    let more = put(&mut g, P, "Divination", Hand);
    cast(&mut g, more, None);
    settle(&mut g);
    assert_eq!(g.hand_count(P), 4);
    assert_eq!(stats(&g, body), (8, 4));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.active == Q);
    assert_eq!(stats(&g, body), (6, 6));
}

//! Bestow decisions, conditional Auras, and Godsend's linked exile.
use super::jou_white_blue_cards::{
    activate, activation, attackers, end_turn, finish, fork, hit, pair, target,
};
use crate::support::*;
use Player::{P0 as P, P1 as Q};
use rustmage::PaidCastOrigin;
use rustmage_core::{cards::*, engine::*};

const NAUTILUS: ManaCost = ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2]);
pub(super) const SIREN: ManaCost = ManaCost::with_symbols(5, &[ChoiceColor::Blue; 2]);
const BRAWLER: ManaCost = ManaCost::with_symbols(4, &[ChoiceColor::White]);

pub(super) fn bestow(g: &mut Game, card: CardId, host: CardId, cost: ManaCost) {
    let action = Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(card),
        face: CastFace::Bestow,
        cost,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    let mut mana = cost.colored;
    mana[5] = cost.generic - 1;
    g.state.players[P.index()].mana = mana;
    reject(g, action.clone());
    g.state.players[P.index()].mana[5] += 1;
    fork(g, action);
    act(g, target(host));
    finish(g);
    pay(g);
    let spell = g.object_view(card);
    assert!(spell.has_subtype("Aura"));
    assert_eq!(spell.kinds & CREATURE_KIND, 0);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn bestow_prices_three_auras_and_preserves_the_creature_on_failed_or_ended_attachment() {
    for (name, cost, body, flies) in [
        ("Crystalline Nautilus", NAUTILUS, (4, 4), false),
        ("Hypnotic Siren", SIREN, (1, 1), true),
        ("Sightless Brawler", BRAWLER, (3, 2), false),
    ] {
        let mut g = scenario(P);
        let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        let creature = |world: &Game| {
            assert_eq!(world.object_view(card).zone, Zone::Battlefield);
            assert!(world.is_creature(card));
            assert!(!world.object_view(card).has_subtype("Aura"));
            assert_eq!(world.object_view(card).attached_to, None);
            assert_eq!(stats(world, card), body);
            assert_eq!(world.keywords(card).contains(Keywords::FLYING), flies);
        };
        let mut normal = g.clone();
        cast(&mut normal, card, None);
        settle(&mut normal);
        creature(&normal);

        bestow(&mut g, card, host, cost);
        let mut blink = g.clone();
        blink.move_object(host, Zone::Exile);
        blink.move_object(host, Zone::Battlefield);
        settle(&mut blink);
        creature(&blink);
        assert_eq!(stats(&blink, host), (2, 2));

        settle(&mut g);
        let aura = g.object_ref(card);
        assert!(!g.is_creature(card));
        assert!(g.object_view(card).has_subtype("Aura"));
        assert_eq!(g.object_view(card).attached_to, Some(g.object_ref(host)));
        assert_eq!(stats(&g, host), (body.0 + 2, body.1 + 2));
        assert_eq!(g.keywords(host).contains(Keywords::FLYING), flies);
        assert_eq!(
            g.object_view(host).controller,
            if name == "Hypnotic Siren" { P } else { Q }
        );
        g.move_object(host, Zone::Graveyard);
        g.state_based_actions();
        assert_eq!(g.object_ref(card), aura);
        creature(&g);
    }
}

#[test]
fn nautilus_sacrifices_the_targeted_permanent_whether_it_is_the_aura_or_its_bearer() {
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let card = put(&mut g, P, "Crystalline Nautilus", Zone::Hand);
    bestow(&mut g, card, host, NAUTILUS);
    settle(&mut g);
    g.state.players[P.index()].mana = [6; 6];
    let mut aura = g.clone();
    let naturalize = put(&mut aura, P, "Naturalize", Zone::Hand);
    cast(&mut aura, naturalize, Some(Target::Card(card)));
    assert_eq!(aura.state.stack.len(), 2);
    pair(&mut aura);
    assert_eq!(aura.object_view(card).zone, Zone::Graveyard);
    assert_eq!(stats(&aura, host), (2, 2));
    settle(&mut aura);
    let icy = put(&mut g, P, "Icy Manipulator", Zone::Battlefield);
    activate(&mut g, icy, Some(host));
    assert_eq!(g.state.stack.len(), 2);
    let trigger = g.state.stack.last().unwrap();
    assert_eq!(trigger.controller, Q);
    assert_eq!(trigger.source().unwrap().object, g.object_ref(host));
    settle(&mut g);
    assert_eq!(g.object_view(host).zone, Zone::Graveyard);
    assert!(g.is_creature(card));
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(card)));
    pair(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    settle(&mut g);
}

#[test]
fn brawler_and_its_bearer_need_company_but_can_attack_together() {
    let mut g = scenario(P);
    let host = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let card = put(&mut g, P, "Sightless Brawler", Zone::Hand);
    bestow(&mut g, card, host, BRAWLER);
    settle(&mut g);
    attackers(&mut g);
    reject(&mut g, Action::Attack { card: host });
    let second = put(&mut g, P, "Sightless Brawler", Zone::Battlefield);
    for (first, other) in [(second, host), (host, second)] {
        let mut branch = g.clone();
        act(&mut branch, Action::Attack { card: first });
        reject(&mut branch, Action::FinishAttackers);
        act(&mut branch, Action::Attack { card: other });
        act(&mut branch, Action::FinishAttackers);
    }
    g.move_object(card, Zone::Graveyard);
    act(&mut g, Action::Attack { card: host });
    act(&mut g, Action::FinishAttackers);
}

#[test]
fn armament_switches_with_the_enchanted_creatures_current_types() {
    let mut g = scenario(P);
    let creature = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let aura = put(&mut g, P, "Armament of Nyx", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(creature)));
    settle(&mut g);
    assert!(!g.keywords(creature).contains(Keywords::DOUBLE_STRIKE));
    for combat in [true, false] {
        hit(&mut g, creature, Target::Player(P), combat);
    }
    assert_eq!(g.state.players[P.index()].life, 20);
    let scare = put(&mut g, P, "Jump Scare", Zone::Hand);
    cast(&mut g, scare, Some(Target::Card(creature)));
    settle(&mut g);
    assert!(g.keywords(creature).contains(Keywords::DOUBLE_STRIKE));
    hit(&mut g, creature, Target::Player(P), true);
    assert_eq!(g.state.players[P.index()].life, 19);
    end_turn(&mut g);
    assert!(!g.keywords(creature).contains(Keywords::DOUBLE_STRIKE));
    hit(&mut g, creature, Target::Player(P), false);
    assert_eq!(g.state.players[P.index()].life, 19);
}

#[test]
fn obstinacy_requires_our_creature_then_sacrifices_only_after_damage_and_target_selection() {
    let mut g = scenario(P);
    let host = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let victim = put(&mut g, Q, "Glorious Anthem", Zone::Battlefield);
    let aura = put(&mut g, P, "Mortal Obstinacy", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: aura });
    reject(&mut g, target(enemy));
    act(&mut g, target(host));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, host), (3, 3));
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(host), Q);
    stolen.state_based_actions();
    assert_eq!(stolen.object_view(aura).zone, Zone::Graveyard);
    hit(&mut g, host, Target::Player(Q), false);
    g.prepare_triggers();
    assert_eq!(g.state.pending, Pending::Priority);
    assert!(g.state.stack.is_empty());
    attackers(&mut g);
    act(&mut g, Action::Attack { card: host });
    act(&mut g, Action::FinishAttackers);
    pair(&mut g);
    act(&mut g, Action::FinishBlockers);
    pair(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 16);
    reject(&mut g, target(enemy));
    act(&mut g, target(victim));
    let mut gone = g.clone();
    gone.move_object(aura, Zone::Graveyard);
    settle(&mut gone);
    assert!(gone.on_battlefield(victim));
    pair(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    settle(&mut decline);
    assert!(decline.on_battlefield(aura) && decline.on_battlefield(victim));
    let object = g.object_ref(aura);
    act(&mut g, Action::Sacrifice { object });
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(stats(&g, host), (2, 2));
}

fn try_bear(g: &Game, player: Player, allowed: bool) {
    let mut branch = g.clone();
    branch.state.active = player;
    branch.state.priority = player;
    branch.state.step = Step::Main2;
    branch.state.players[player.index()].mana = [6; 6];
    let card = put(&mut branch, player, "Bear Cub", Zone::Hand);
    if allowed {
        cast(&mut branch, card, None);
        settle(&mut branch);
        assert!(branch.on_battlefield(card));
    } else {
        assert!(!branch.legal_actions().iter().any(
            |a| matches!(a,Action::AnnounceCast{card:id}|Action::Cast{card:id,..} if *id==card)
        ));
        reject(&mut branch, Action::AnnounceCast { card });
    }
}

#[test]
fn godsend_exiles_on_either_side_of_a_block_and_prohibits_the_linked_name_for_opponents() {
    for blocking in [false, true] {
        let mut g = scenario(P);
        let equipment = put(&mut g, P, "Godsend", Zone::Battlefield);
        let host = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
        reject(&mut g, activation(equipment));
        g.state.players[P.index()].mana[5] = 3;
        act(&mut g, activation(equipment));
        reject(&mut g, target(enemy));
        act(&mut g, target(host));
        pay(&mut g);
        settle(&mut g);
        assert_eq!(stats(&g, host), (6, 6));
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
        let (attacker, blocker) = if blocking {
            g.state.active = Q;
            g.state.priority = Q;
            (enemy, host)
        } else {
            (host, enemy)
        };
        attackers(&mut g);
        act(&mut g, Action::Attack { card: attacker });
        act(&mut g, Action::FinishAttackers);
        pair(&mut g);
        act(&mut g, Action::Block { blocker, attacker });
        act(&mut g, Action::FinishBlockers);
        assert_eq!(g.state.stack.len(), 1);
        assert!(g.state.stack[0].targets.is_empty());
        pair(&mut g);
        assert_eq!(g.actor(), Some(P));
        let mut no = g.clone();
        act(&mut no, Action::ChooseOptional { accept: false });
        assert!(no.on_battlefield(enemy));
        assert!(no.observe(P).ability_exile_links.is_empty());
        let object = g.object_ref(enemy);
        fork(&mut g, Action::SelectResolutionExile { object });
        assert_eq!(g.object_view(enemy).zone, Zone::Exile);
        let links = g.observe(P).ability_exile_links;
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].exile.source, g.object_ref(equipment));
        assert_eq!(links[0].exile.exiled, g.object_ref(enemy));
        try_bear(&g, Q, false);
        try_bear(&g, P, true);
        g.move_object(equipment, Zone::Exile);
        g.move_object(equipment, Zone::Battlefield);
        try_bear(&g, Q, true);
    }
}

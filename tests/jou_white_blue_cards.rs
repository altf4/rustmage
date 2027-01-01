//! Journey into Nyx. White and blue permanents and returning cards.
use crate::support::*;
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

pub(super) fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
pub(super) fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}
pub(super) fn finish(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}
pub(super) fn activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}
pub(super) fn activate(g: &mut Game, card: CardId, recipient: Option<CardId>) {
    act(g, activation(card));
    if let Some(id) = recipient {
        act(g, target(id));
    }
    finish(g);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
pub(super) fn fork(g: &mut Game, action: Action) {
    let before = g.snapshot();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut branch = g.clone();
    branch
        .apply_index(g.actor().unwrap(), g.revision(), index)
        .unwrap();
    act(g, action.clone());
    assert_eq!(g.snapshot(), branch.snapshot());
    branch.restore(&before).unwrap();
    act(&mut branch, action);
    assert_eq!(g.snapshot(), branch.snapshot());
}
pub(super) fn attackers(g: &mut Game) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
}
pub(super) fn hit(g: &mut Game, source: CardId, target: Target, combat: bool) {
    g.apply_damage_batch(&[DamageEvent {
        source: g.damage_source(source),
        target,
        amount: 1,
        combat,
        preventable: true,
    }]);
    g.advance_replacements(true);
}
pub(super) fn end_turn(g: &mut Game) {
    let old = g.state.turn;
    g.state.step = Step::End;
    g.give_priority();
    pair(g);
    assert_ne!(g.state.turn, old);
}

#[test]
fn aegis_protects_its_controller_from_opposing_targets_only() {
    let mut g = scenario(P);
    let aegis = put(&mut g, P, "Aegis of the Gods", Zone::Hand);
    let own = put(&mut g, P, "Shock", Zone::Hand);
    let opposing = put(&mut g, Q, "Shock", Zone::Hand);
    cast(&mut g, aegis, None);
    settle(&mut g);
    assert_eq!(stats(&g, aegis), (2, 1));
    cast(&mut g, own, Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 18);
    act(&mut g, Action::Pass);
    let mut gone = g.clone();
    gone.move_object(aegis, Zone::Graveyard);
    cast(&mut gone, opposing, Some(Target::Player(P)));
    settle(&mut gone);
    assert_eq!(gone.state.players[P.index()].life, 16);
    act(&mut g, Action::AnnounceCast { card: opposing });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    act(&mut g, target(aegis));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(aegis).zone, Zone::Graveyard);
}

#[test]
fn heliod_and_cloaked_siren_flash_in_on_the_opposing_turn() {
    let mut g = scenario(Q);
    let friendly = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let dictate = put(&mut g, P, "Dictate of Heliod", Zone::Hand);
    let siren = put(&mut g, P, "Cloaked Siren", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, dictate, None);
    settle(&mut g);
    assert_eq!(stats(&g, friendly), (4, 4));
    assert_eq!(stats(&g, enemy), (2, 2));
    act(&mut g, Action::Pass);
    cast(&mut g, siren, None);
    settle(&mut g);
    assert_eq!(stats(&g, siren), (5, 4));
    assert!(g.keywords(siren).contains(Keywords::FLYING));
    g.move_object(dictate, Zone::Graveyard);
    assert_eq!(stats(&g, siren), (3, 2));
    assert_eq!(stats(&g, friendly), (2, 2));
}

#[test]
fn rhetoric_counts_both_players_casts_before_and_after_entry() {
    let mut g = scenario(P);
    let eidolon = put(&mut g, P, "Eidolon of Rhetoric", Zone::Hand);
    let bear = put(&mut g, P, "Bear Cub", Zone::Hand);
    let first = put(&mut g, Q, "Shock", Zone::Hand);
    let second = put(&mut g, Q, "Shock", Zone::Hand);
    cast(&mut g, eidolon, None);
    settle(&mut g);
    assert_eq!(stats(&g, eidolon), (1, 4));
    reject(&mut g, Action::AnnounceCast { card: bear });
    act(&mut g, Action::Pass);
    cast(&mut g, first, Some(Target::Player(P)));
    settle(&mut g);
    let mut later = g.clone();
    end_turn(&mut later);
    later.state.players[Q.index()].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut later, second, Some(Target::Player(P)));
    settle(&mut later);
    assert_eq!(later.state.players[P.index()].life, 16);
    act(&mut g, Action::Pass);
    reject(&mut g, Action::AnnounceCast { card: second });
    g.move_object(eidolon, Zone::Graveyard);
    cast(&mut g, second, Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 16);
}

#[test]
fn ram_gains_only_on_our_upkeep_and_kruphix_adds_a_draw_for_each_player() {
    let mut g = scenario(Q);
    let ram = put(&mut g, P, "Nyx-Fleece Ram", Zone::Battlefield);
    assert_eq!(stats(&g, ram), (0, 5));
    let dictate = put(&mut g, P, "Dictate of Kruphix", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, dictate, None);
    settle(&mut g);
    for active in [Q, P] {
        g.state.active = active;
        g.begin_step(Step::Upkeep);
        g.give_priority();
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(
            g.state.players[P.index()].life,
            if active == P { 21 } else { 20 }
        );
        assert_eq!(g.state.players[Q.index()].life, 20);
        let before = g.state.players[active.index()].library.len();
        pair(&mut g);
        assert_eq!(g.state.step, Step::Draw);
        assert_eq!(g.state.players[active.index()].library.len(), before - 1);
        settle(&mut g);
        assert_eq!(g.state.players[active.index()].library.len(), before - 2);
    }
    assert_eq!(g.state.players[P.index()].library.len(), 6);
    assert_eq!(g.state.players[Q.index()].library.len(), 6);
}

#[test]
fn godhunter_checks_the_defender_only_when_attacks_are_declared() {
    let mut g = scenario(P);
    let octopus = put(&mut g, P, "Godhunter Octopus", Zone::Battlefield);
    let land = put(&mut g, Q, "Island", Zone::Battlefield);
    put(&mut g, P, "Glorious Anthem", Zone::Battlefield);
    let mut denied = g.clone();
    attackers(&mut denied);
    reject(&mut denied, Action::Attack { card: octopus });
    let mut enchantment = g.clone();
    put(&mut enchantment, Q, "Glorious Anthem", Zone::Battlefield);
    attackers(&mut enchantment);
    act(&mut enchantment, Action::Attack { card: octopus });
    let aura = put(&mut g, P, "Fertile Ground", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(land)));
    settle(&mut g);
    attackers(&mut g);
    act(&mut g, Action::Attack { card: octopus });
    act(&mut g, Action::FinishAttackers);
    g.move_object(aura, Zone::Graveyard);
    pair(&mut g);
    act(&mut g, Action::FinishBlockers);
    pair(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 14);
}

#[test]
fn stonewise_fortifier_prevents_only_the_chosen_sources_hits_for_one_turn() {
    let mut g = scenario(P);
    let fort = put(&mut g, P, "Stonewise Fortifier", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.state.players[P.index()].mana = [1, 0, 0, 0, 0, 3];
    reject(&mut g, activation(fort));
    g.state.players[P.index()].mana[5] = 4;
    activate(&mut g, fort, Some(enemy));
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert!(!g.object_view(fort).tapped);
    for combat in [true, false] {
        hit(&mut g, enemy, Target::Card(fort), combat);
    }
    assert_eq!(g.object_view(fort).damage, 0);
    hit(&mut g, enemy, Target::Card(other), false);
    hit(&mut g, other, Target::Card(fort), false);
    assert_eq!(g.object_view(other).damage, 1);
    assert_eq!(g.object_view(fort).damage, 1);
    end_turn(&mut g);
    hit(&mut g, enemy, Target::Card(fort), false);
    assert_eq!(g.object_view(fort).damage, 1);
}

#[test]
fn thassas_ire_taps_untaps_or_leaves_the_target_as_it_is() {
    for tapped in [true, false] {
        let mut g = scenario(P);
        let ire = put(&mut g, P, "Thassa's Ire", Zone::Battlefield);
        let creature = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        g.state.objects[creature as usize].tapped = tapped;
        g.state.players[P.index()].mana = [0, 1, 0, 0, 0, 2];
        reject(&mut g, activation(ire));
        g.state.players[P.index()].mana[5] = 3;
        act(&mut g, activation(ire));
        reject(&mut g, target(ire));
        act(&mut g, target(creature));
        pay(&mut g);
        pair(&mut g);
        for accept in [false, true] {
            let mut branch = g.clone();
            act(&mut branch, Action::ChooseOptional { accept });
            settle(&mut branch);
            assert_eq!(branch.object_view(creature).tapped, tapped ^ accept);
            assert_eq!(branch.state.players[P.index()].mana, [0; 6]);
        }
    }
}

#[test]
fn mastiff_and_starfish_require_an_available_tap() {
    let mut g = scenario(P);
    let mastiff = put(&mut g, P, "Akroan Mastiff", Zone::Battlefield);
    let starfish = put(&mut g, P, "Sigiled Starfish", Zone::Battlefield);
    let giant = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.state.players[P.index()].mana = [0; 6];
    reject(&mut g, activation(mastiff));
    g.state.players[P.index()].mana[0] = 1;
    g.state.objects[mastiff as usize].summoning_sick = true;
    reject(&mut g, activation(mastiff));
    g.state.objects[mastiff as usize].summoning_sick = false;
    activate(&mut g, mastiff, Some(giant));
    assert!(g.object_view(mastiff).tapped);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert!(!g.object_view(giant).tapped);
    settle(&mut g);
    assert!(g.object_view(giant).tapped);
    let top = put(&mut g, P, "Island", Zone::Library);
    activate(&mut g, starfish, None);
    assert!(g.object_view(starfish).tapped);
    reject(&mut g, activation(starfish));
    pair(&mut g);
    assert!(g.observe(Q).library_choice.is_none());
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].library[0], top);
    reject(&mut g, activation(starfish));
}

#[test]
fn oppressive_rays_makes_a_required_attack_optional_even_with_mana() {
    let mut g = scenario(P);
    let juggernaut = put(&mut g, P, "Juggernaut", Zone::Battlefield);
    let mut forced = g.clone();
    attackers(&mut forced);
    reject(&mut forced, Action::FinishAttackers);
    let rays = put(&mut g, P, "Oppressive Rays", Zone::Hand);
    cast(&mut g, rays, Some(Target::Card(juggernaut)));
    settle(&mut g);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 3];
    attackers(&mut g);
    act(&mut g, Action::FinishAttackers);
    assert!(!g.object_view(juggernaut).tapped);
    assert_eq!(g.state.players[P.index()].mana[5], 3);
}

#[test]
fn reprisal_checks_four_power_again_on_resolution() {
    let mut g = scenario(P);
    let three = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let four = put(&mut g, Q, "Rumbling Baloth", Zone::Battlefield);
    let reprisal = put(&mut g, P, "Reprisal", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: reprisal });
    reject(&mut g, target(three));
    act(&mut g, target(four));
    pay(&mut g);
    let mut unchanged = g.clone();
    settle(&mut unchanged);
    assert_eq!(unchanged.object_view(four).zone, Zone::Graveyard);
    let shrink = put(&mut g, P, "Moment of Craving", Zone::Hand);
    cast(&mut g, shrink, Some(Target::Card(four)));
    settle(&mut g);
    assert_eq!(stats(&g, four), (2, 2));
    assert_eq!(g.object_view(four).zone, Zone::Battlefield);
}

#[test]
fn cranes_fly_and_can_supply_a_creature_that_cannot_be_blocked() {
    let mut g = scenario(P);
    let siren = put(&mut g, P, "Triton Shorestalker", Zone::Battlefield);
    let cranes = put(&mut g, P, "Supply-Line Cranes", Zone::Hand);
    let ground = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    cast(&mut g, cranes, None);
    pair(&mut g);
    act(&mut g, target(siren));
    settle(&mut g);
    assert!(g.keywords(cranes).contains(Keywords::FLYING));
    assert_eq!(stats(&g, cranes), (2, 4));
    assert_eq!(g.counter_count(siren, CounterKind::PlusOne), 1);
    assert_eq!(stats(&g, siren), (2, 2));
    attackers(&mut g);
    for card in [ground, siren] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    pair(&mut g);
    reject(
        &mut g,
        Action::Block {
            blocker,
            attacker: siren,
        },
    );
    act(
        &mut g,
        Action::Block {
            blocker,
            attacker: ground,
        },
    );
    act(&mut g, Action::FinishBlockers);
    pair(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 18);
}

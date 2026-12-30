//! Played checks for Eldritch Moon's black and red additions.
#[path = "support/mod.rs"]
mod support;

use rustmage as _;
use rustmage_core::{cards::*, engine::*};
use support::*;

const P: Player = Player::P0;

fn emn(g: &mut Game, owner: Player, name: &str, zone: Zone) -> CardId {
    spawn(g, owner, Card::from_name(name).unwrap(), zone)
}

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn target(g: &mut Game, target: Target) {
    act(g, Action::ChooseTarget { target });
}

fn choose_targets(g: &mut Game, targets: &[Target]) {
    for &subject in targets {
        target(g, subject);
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

fn activate(g: &mut Game, card: CardId, ability: u16) {
    act(
        g,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn pay_if_pending(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

fn order_triggers(g: &mut Game) {
    for _ in 0..8 {
        if !matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(g, |action| matches!(action, Action::PutTrigger { .. }));
    }
    panic!("unexpected number of simultaneous triggers");
}

fn start_attackers(g: &mut Game) {
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    order_triggers(g);
    passes(g);
}

fn attack(g: &mut Game, card: CardId) {
    act(g, Action::Attack { card });
    act(g, Action::FinishAttackers);
}

fn block(blocker: CardId, attacker: CardId) -> Action {
    Action::Block { blocker, attacker }
}

fn token_count(g: &Game, player: Player, name: &str) -> usize {
    g.controlled_token_ids(player)
        .filter(|&id| g.object_view(id).name() == name)
        .count()
}

fn madness_offer(g: &mut Game, card: CardId, payment: Mana, targets: &[Target]) {
    let outlet = put(g, P, "Olivia's Dragoon", Zone::Battlefield);
    activate(g, outlet, 0);
    act(
        g,
        Action::ChooseAdditionalCost {
            object: g.object_ref(card),
        },
    );
    pay_if_pending(g);
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    g.state.players[P.index()].mana = payment;
    passes(g);
    act(
        g,
        Action::CastExiledDuringResolution {
            object: g.object_ref(card),
            face: CastFace::Normal,
        },
    );
    choose_targets(g, targets);
    act(g, Action::PayCosts { payment });
    if g.legal_actions().contains(&Action::FinishResolutionCasts) {
        act(g, Action::FinishResolutionCasts);
    }
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Madness
    );
}

#[test]
fn abandon_reason_two_targets_and_madness() {
    let mut g = scenario(P);
    let spell = emn(&mut g, P, "Abandon Reason", Zone::Hand);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let wolf = put(&mut g, P.other(), "Hill Giant", Zone::Battlefield);
    let mut empty = g.clone();
    announce(&mut empty, spell, &[]);
    settle(&mut empty);
    assert_eq!(stats(&empty, bear), (2, 2));
    madness_offer(
        &mut g,
        spell,
        [0, 0, 0, 1, 0, 1],
        &[Target::Card(bear), Target::Card(wolf)],
    );
    g.move_object(wolf, Zone::Exile);
    g.move_object(wolf, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(stats(&g, bear), (3, 2));
    assert!(g.keywords(bear).contains(Keywords::FIRST_STRIKE));
    assert!(!g.keywords(wolf).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn assembled_alphas_deals_one_joint_block_pair_packet() {
    let mut g = scenario(P);
    let source = emn(&mut g, P, "Assembled Alphas", Zone::Battlefield);
    let a = put(&mut g, P.other(), "Serra Angel", Zone::Battlefield);
    let b = put(&mut g, P.other(), "Hill Giant", Zone::Battlefield);
    start_attackers(&mut g);
    attack(&mut g, source);
    passes(&mut g);
    act(&mut g, block(a, source));
    act(&mut g, block(b, source));
    act(&mut g, Action::FinishBlockers);
    order_triggers(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    g.move_object(a, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.object_view(a).zone, Zone::Exile);
    assert_eq!(g.object_view(b).zone, Zone::Graveyard);
    assert_eq!(g.state.players[P.other().index()].life, 14);
}

#[test]
fn bedlam_reveler_discounts_spells_discards_and_has_prowess() {
    let mut g = scenario(P);
    let devil = emn(&mut g, P, "Bedlam Reveler", Zone::Hand);
    let discard = put(&mut g, P, "Bear Cub", Zone::Hand);
    put(&mut g, P, "Shock", Zone::Graveyard);
    put(&mut g, P, "Divination", Zone::Graveyard);
    put(&mut g, P, "Forest", Zone::Graveyard);
    act(&mut g, Action::AnnounceCast { card: devil });
    assert_eq!(g.observe(P).announcing_cost.unwrap().generic, 4);
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 2, 0, 4],
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(g.hand_count(P), 3);
    let bolt = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, bolt, Some(Target::Player(P.other())));
    settle(&mut g);
    assert_eq!(stats(&g, devil), (4, 5));
}

#[test]
fn blood_mist_targets_only_its_controllers_creature_at_combat() {
    let mut g = scenario(P);
    let enchantment = emn(&mut g, P, "Blood Mist", Zone::Hand);
    let ours = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut g, enchantment, None);
    settle(&mut g);
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(theirs),
        },
    );
    target(&mut g, Target::Card(ours));
    settle(&mut g);
    assert!(g.keywords(ours).contains(Keywords::DOUBLE_STRIKE));
    assert!(!g.keywords(theirs).contains(Keywords::DOUBLE_STRIKE));
}

#[test]
fn bloodhall_priest_rechecks_empty_hand_on_entry_and_attack() {
    let mut g = scenario(P);
    let priest = emn(&mut g, P, "Bloodhall Priest", Zone::Hand);
    madness_offer(&mut g, priest, [0, 0, 1, 1, 0, 1], &[]);
    // The discarded creature enters first. Add a card after its trigger chooses a target.
    passes(&mut g);
    target(&mut g, Target::Player(P.other()));
    let extra = put(&mut g, P, "Forest", Zone::Hand);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 20);
    g.move_object(extra, Zone::Graveyard);
    g.state.objects[priest as usize].summoning_sick = false;
    start_attackers(&mut g);
    attack(&mut g, priest);
    target(&mut g, Target::Player(P.other()));
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
}

#[test]
fn certain_death_drains_even_when_destruction_fails() {
    let mut g = scenario(P);
    let spell = emn(&mut g, P, "Certain Death", Zone::Hand);
    let victim = put(&mut g, P.other(), "Darksteel Myr", Zone::Battlefield);
    cast(&mut g, spell, Some(Target::Card(victim)));
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Battlefield);
    assert_eq!([g.state.players[0].life, g.state.players[1].life], [22, 18]);
}

#[test]
fn deranged_whelp_menace_rejects_the_single_blocker() {
    let mut g = scenario(P);
    let whelp = emn(&mut g, P, "Deranged Whelp", Zone::Battlefield);
    let a = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    start_attackers(&mut g);
    attack(&mut g, whelp);
    passes(&mut g);
    act(&mut g, block(a, whelp));
    reject(&mut g, Action::FinishBlockers);
    act(&mut g, block(b, whelp));
    act(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.blocks, [(a, whelp), (b, whelp)]);
}

#[test]
fn dusk_feaster_discount_counts_four_distinct_graveyard_types() {
    let mut g = scenario(P);
    let vampire = emn(&mut g, P, "Dusk Feaster", Zone::Hand);
    for name in ["Forest", "Forest", "Shock", "Bear Cub"] {
        put(&mut g, P, name, Zone::Graveyard);
    }
    let mut three = g.clone();
    act(&mut three, Action::AnnounceCast { card: vampire });
    assert_eq!(three.observe(P).announcing_cost.unwrap().generic, 5);
    put(&mut g, P, "Divination", Zone::Graveyard);
    act(&mut g, Action::AnnounceCast { card: vampire });
    assert_eq!(g.observe(P).announcing_cost.unwrap().generic, 3);
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 2, 0, 0, 3],
        },
    );
    settle(&mut g);
    assert!(g.keywords(vampire).contains(Keywords::FLYING));
    assert_eq!(stats(&g, vampire), (4, 5));
}

#[test]
fn galvanic_bombardment_only_counts_matching_owned_graveyard_cards() {
    let mut g = scenario(P);
    let spell = emn(&mut g, P, "Galvanic Bombardment", Zone::Hand);
    for owner in [P, P, P.other()] {
        emn(&mut g, owner, "Galvanic Bombardment", Zone::Graveyard);
    }
    put(&mut g, P, "Shock", Zone::Graveyard);
    let dragon = put(&mut g, P.other(), "Shivan Dragon", Zone::Battlefield);
    cast(&mut g, spell, Some(Target::Card(dragon)));
    settle(&mut g);
    assert_eq!(g.object_view(dragon).damage, 4);
}

#[test]
fn hanweir_garrison_creates_two_red_humans_already_attacking() {
    let mut g = scenario(P);
    let garrison = emn(&mut g, P, "Hanweir Garrison", Zone::Battlefield);
    start_attackers(&mut g);
    attack(&mut g, garrison);
    settle(&mut g);
    let humans: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(humans.len(), 2);
    for human in humans {
        let view = g.object_view(human);
        assert_eq!(
            (view.name(), view.colors, view.power, view.toughness),
            ("Human Token", 8, 1, 1)
        );
        assert!(view.tapped);
        assert!(
            g.state
                .attackers
                .iter()
                .any(|attacker| attacker.card == human)
        );
    }
}

#[test]
fn incendiary_flow_tracks_lethal_damage_on_exact_creatures() {
    let mut g = scenario(P);
    let spell = emn(&mut g, P, "Incendiary Flow", Zone::Hand);
    let victim = put(&mut g, P.other(), "Serra Angel", Zone::Battlefield);
    let wrath = put(&mut g, P, "Day of Judgment", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(victim)));
    settle(&mut g);
    assert_eq!(g.object_view(victim).damage, 3);
    cast(&mut g, wrath, None);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
}

#[test]
fn insatiable_gorgers_attacks_and_casts_for_madness() {
    let mut g = scenario(P);
    let gorgers = emn(&mut g, P, "Insatiable Gorgers", Zone::Hand);
    madness_offer(&mut g, gorgers, [0, 0, 0, 1, 0, 3], &[]);
    settle(&mut g);
    assert_eq!(stats(&g, gorgers), (5, 3));
    g.state.objects[gorgers as usize].summoning_sick = false;
    start_attackers(&mut g);
    reject(&mut g, Action::FinishAttackers);
    attack(&mut g, gorgers);
    assert_eq!(g.state.attackers[0].card, gorgers);
}

#[test]
fn markov_crusader_checks_another_vampire_and_gains_life() {
    let mut g = scenario(P);
    let crusader = emn(&mut g, P, "Markov Crusader", Zone::Hand);
    put(&mut g, P.other(), "Vampire Nighthawk", Zone::Battlefield);
    cast(&mut g, crusader, None);
    settle(&mut g);
    assert!(!g.keywords(crusader).contains(Keywords::HASTE));
    put(&mut g, P, "Olivia's Dragoon", Zone::Battlefield);
    assert!(g.keywords(crusader).contains(Keywords::HASTE));
    start_attackers(&mut g);
    attack(&mut g, crusader);
    passes(&mut g);
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!([g.state.players[0].life, g.state.players[1].life], [24, 16]);
}

#[test]
fn tree_of_perdition_exchanges_life_and_toughness_atomically() {
    let mut g = scenario(P);
    let tree = emn(&mut g, P, "Tree of Perdition", Zone::Battlefield);
    g.add_counter(tree, CounterKind::PlusOne, 1);
    assert!(g.keywords(tree).contains(Keywords::DEFENDER));
    activate(&mut g, tree, 0);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    target(&mut g, Target::Player(P.other()));
    pay_if_pending(&mut g);
    let mut gone = g.clone();
    gone.move_object(tree, Zone::Exile);
    settle(&mut gone);
    assert_eq!(gone.state.players[1].life, 20);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 14);
    assert_eq!(stats(&g, tree), (1, 21));
}

#[test]
fn vampire_cutthroat_skulk_and_lifelink_are_live() {
    let mut g = scenario(P);
    let vampire = emn(&mut g, P, "Vampire Cutthroat", Zone::Battlefield);
    let larger = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    start_attackers(&mut g);
    attack(&mut g, vampire);
    passes(&mut g);
    reject(&mut g, block(larger, vampire));
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!([g.state.players[0].life, g.state.players[1].life], [21, 19]);
}

#[test]
fn weaver_of_lightning_targets_an_opponent_creature_on_own_spell() {
    let mut g = scenario(P);
    let weaver = emn(&mut g, P, "Weaver of Lightning", Zone::Battlefield);
    let victim = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Player(P.other())));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(weaver),
        },
    );
    target(&mut g, Target::Card(victim));
    settle(&mut g);
    assert_eq!(g.object_view(victim).damage, 1);
    assert!(g.keywords(weaver).contains(Keywords::REACH));
}

#[test]
fn mirrorwing_dragon_copies_for_the_original_casters_other_creatures() {
    for caster in [P, P.other()] {
        let mut g = scenario(caster);
        let dragon = emn(&mut g, P, "Mirrorwing Dragon", Zone::Battlefield);
        let own = put(&mut g, caster, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, caster.other(), "Bear Cub", Zone::Battlefield);
        let growth = put(&mut g, caster, "Giant Growth", Zone::Hand);
        cast(&mut g, growth, Some(Target::Card(dragon)));
        settle(&mut g);
        assert_eq!(stats(&g, own), (5, 5));
        assert_eq!(stats(&g, other), (2, 2));
        assert_eq!(stats(&g, dragon), (7, 8));
    }
}

#[test]
fn impetuous_devils_requires_the_chosen_blocker_and_sacrifices_at_end() {
    let mut g = scenario(P);
    let devils = emn(&mut g, P, "Impetuous Devils", Zone::Battlefield);
    let required = put(&mut g, P.other(), "Ornithopter", Zone::Battlefield);
    let ours = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    assert!(
        g.keywords(devils)
            .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
    );
    start_attackers(&mut g);
    attack(&mut g, devils);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ours),
        },
    );
    choose_targets(&mut g, &[Target::Card(required)]);
    settle(&mut g);
    passes(&mut g);
    reject(&mut g, Action::FinishBlockers);
    act(&mut g, block(required, devils));
    act(&mut g, Action::FinishBlockers);
    g.begin_step(Step::End);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(devils).zone, Zone::Graveyard);
}

#[test]
fn oath_of_liliana_uses_actual_planeswalker_entry_and_opponent_choice() {
    let mut g = scenario(P);
    let narset = put(&mut g, P, "Narset, Parter of Veils", Zone::Hand);
    let oath = emn(&mut g, P, "Oath of Liliana", Zone::Hand);
    let victim = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    let spare = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut g, narset, None);
    settle(&mut g);
    g.move_object(narset, Zone::Exile);
    cast(&mut g, oath, None);
    passes(&mut g);
    passes(&mut g);
    act(
        &mut g,
        Action::Sacrifice {
            object: g.object_ref(victim),
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(g.object_view(spare).zone, Zone::Battlefield);
    g.begin_step(Step::End);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(token_count(&g, P, "Zombie Token"), 1);
}

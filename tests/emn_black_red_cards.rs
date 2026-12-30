//! Played checks for Eldritch Moon's black and red additions.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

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
    let in_hand = g.object_ref(card);
    act(g, Action::ChooseAdditionalCost { object: in_hand });
    pay_if_pending(g);
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    g.state.players[P.index()].mana = payment;
    passes(g);
    let in_exile = g.object_ref(card);
    act(
        g,
        Action::CastExiledDuringResolution {
            object: in_exile,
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
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 2, 0, 4],
        },
    );
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().payment,
        [0, 0, 0, 2, 0, 4]
    );
    passes(&mut g);
    passes(&mut g);
    assert_eq!(g.actor(), Some(P));
    act(&mut g, Action::Discard { card: discard });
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
    g.begin_step(Step::End);
    g.prepare_triggers();
    passes(&mut g);
    assert!(!g.keywords(ours).contains(Keywords::DOUBLE_STRIKE));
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
    let victim = put(&mut g, P.other(), "Seraph of the Suns", Zone::Battlefield);
    cast(&mut g, spell, Some(Target::Card(victim)));
    let mut illegal = g.clone();
    illegal.move_object(victim, Zone::Exile);
    settle(&mut illegal);
    assert_eq!(
        [illegal.state.players[0].life, illegal.state.players[1].life],
        [20, 20]
    );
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
    let reduced = [0, 0, 2, 0, 0, 3];
    g.state.players[P.index()].mana = reduced;
    let mut three = g.clone();
    reject(&mut three, Action::AnnounceCast { card: vampire });
    put(&mut g, P, "Divination", Zone::Graveyard);
    act(&mut g, Action::AnnounceCast { card: vampire });
    act(&mut g, Action::PayCosts { payment: reduced });
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, reduced);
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
    let victim = g.object_ref(victim);
    act(&mut g, Action::Sacrifice { object: victim });
    settle(&mut g);
    assert_eq!(g.object_view(victim.card).zone, Zone::Graveyard);
    assert_eq!(g.object_view(spare).zone, Zone::Battlefield);
    g.begin_step(Step::End);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(token_count(&g, P, "Zombie Token"), 1);
}

fn pay_materials(g: &mut Game, materials: &[CardId]) {
    let mut paid = 0;
    for _ in 0..16 {
        if g.state.announcing.is_none() {
            assert_eq!(paid, materials.len());
            return;
        }
        if matches!(g.state.pending, Pending::AdditionalCost { .. }) {
            assert!(
                g.observe(g.actor().unwrap().other())
                    .additional_cost
                    .is_none()
            );
            let object = g.object_ref(materials[paid]);
            act(g, Action::ChooseAdditionalCost { object });
            paid += 1;
        } else {
            choose(g, |action| {
                matches!(
                    action,
                    Action::PayCosts { .. }
                        | Action::ChooseCastCost { .. }
                        | Action::BeginOrderedCosts
                )
            });
        }
    }
    panic!("payment did not complete");
}

fn cast_mode(g: &mut Game, spell: CardId, mode: u16, subjects: &[Target]) {
    act(g, Action::AnnounceCast { card: spell });
    act(g, Action::ChooseMode { mode });
    choose_targets(g, subjects);
}

fn choose_card(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    choose_object(g, object);
}

fn choose_object(g: &mut Game, object: ObjectRef) {
    choose(g, |action| match *action {
        Action::ChooseEffectObject { object: chosen }
        | Action::ChooseRevealedDiscard { object: chosen }
        | Action::SelectGraveyardReturn { object: chosen }
        | Action::Sacrifice { object: chosen } => chosen == object,
        Action::ChooseHandCard { object: chosen } => chosen == Some(object),
        Action::Discard { card } | Action::ChooseSearchGraveyard { card } => card == object.card,
        _ => false,
    });
}

#[test]
fn escalate_pumps_each_chosen_target_at_the_printed_cost() {
    for (name, color, extra) in [("Borrowed Hostility", 3, 3), ("Borrowed Malevolence", 2, 2)] {
        let mut g = scenario(P);
        let spell = emn(&mut g, P, name, Zone::Hand);
        let a = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let b = put(&mut g, P.other(), "Hill Giant", Zone::Battlefield);
        let mut one = g.clone();
        cast_mode(&mut one, spell, 0, &[Target::Card(a)]);
        let mut payment = [0; 6];
        payment[color] = 1;
        act(&mut one, Action::PayCosts { payment });
        settle(&mut one);
        assert_eq!(stats(&one, a), if color == 3 { (6, 3) } else { (4, 4) });
        assert_eq!(stats(&one, b), (3, 3));

        cast_mode(&mut g, spell, 2, &[Target::Card(a), Target::Card(b)]);
        payment[5] = extra;
        act(&mut g, Action::PayCosts { payment });
        settle(&mut g);
        if color == 3 {
            assert_eq!(stats(&g, a), (6, 3));
            assert!(g.keywords(b).contains(Keywords::FIRST_STRIKE));
            assert!(!g.keywords(a).contains(Keywords::FIRST_STRIKE));
        } else {
            assert_eq!(stats(&g, a), (4, 4));
            assert_eq!(stats(&g, b), (2, 2));
        }
    }
}

#[test]
fn collective_brutality_requires_distinct_material_and_resolves_all_modes() {
    let mut g = scenario(P);
    let spell = emn(&mut g, P, "Collective Brutality", Zone::Hand);
    let a = put(&mut g, P, "Forest", Zone::Hand);
    let b = put(&mut g, P, "Island", Zone::Hand);
    let bolt = put(&mut g, P.other(), "Shock", Zone::Hand);
    let land = put(&mut g, P.other(), "Swamp", Zone::Hand);
    let victim = put(&mut g, P.other(), "Hill Giant", Zone::Battlefield);
    let mut one = g.clone();
    cast_mode(&mut one, spell, 3, &[Target::Player(P.other())]);
    pay_materials(&mut one, &[]);
    settle(&mut one);
    assert_eq!(one.object_view(a).zone, Zone::Hand);
    assert_eq!(one.object_view(b).zone, Zone::Hand);
    assert_eq!(one.state.players[1].life, 18);

    cast_mode(
        &mut g,
        spell,
        6,
        &[
            Target::Player(P.other()),
            Target::Card(victim),
            Target::Player(P.other()),
        ],
    );
    pay_materials(&mut g, &[a, b]);
    assert_eq!(g.object_view(a).zone, Zone::Graveyard);
    assert_eq!(g.object_view(b).zone, Zone::Graveyard);
    passes(&mut g);
    assert!(g.observe(P).known_hand.contains(&g.object_ref(land)));
    let discarded = g.object_ref(bolt);
    choose_object(&mut g, discarded);
    settle(&mut g);
    assert_eq!(g.object_view(bolt).zone, Zone::Graveyard);
    assert_eq!(g.object_view(land).zone, Zone::Hand);
    assert_eq!(stats(&g, victim), (1, 1));
    assert_eq!([g.state.players[0].life, g.state.players[1].life], [22, 18]);
}

#[test]
fn collective_defiance_and_savage_alliance_keep_distinct_groups() {
    let mut defiance = scenario(P);
    let spell = emn(&mut defiance, P, "Collective Defiance", Zone::Hand);
    let held = put(&mut defiance, P.other(), "Shock", Zone::Hand);
    let victim = put(&mut defiance, P.other(), "Hill Giant", Zone::Battlefield);
    cast_mode(
        &mut defiance,
        spell,
        6,
        &[
            Target::Player(P.other()),
            Target::Card(victim),
            Target::Player(P.other()),
        ],
    );
    act(
        &mut defiance,
        Action::PayCosts {
            payment: [0, 0, 0, 2, 0, 3],
        },
    );
    passes(&mut defiance);
    assert_eq!(defiance.actor(), Some(P.other()));
    act(&mut defiance, Action::Discard { card: held });
    settle(&mut defiance);
    assert_eq!(defiance.object_view(held).zone, Zone::Graveyard);
    assert_eq!(defiance.hand_count(P.other()), 1);
    assert_eq!(defiance.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(defiance.state.players[1].life, 17);

    let mut savage = scenario(P);
    let spell = emn(&mut savage, P, "Savage Alliance", Zone::Hand);
    let friend = put(&mut savage, P, "Hill Giant", Zone::Battlefield);
    let victim = put(&mut savage, P.other(), "Serra Angel", Zone::Battlefield);
    let collateral = put(&mut savage, P.other(), "Hill Giant", Zone::Battlefield);
    cast_mode(
        &mut savage,
        spell,
        6,
        &[
            Target::Player(P),
            Target::Card(victim),
            Target::Player(P.other()),
        ],
    );
    act(
        &mut savage,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 4],
        },
    );
    settle(&mut savage);
    assert!(savage.keywords(friend).contains(Keywords::TRAMPLE));
    assert!(!savage.keywords(collateral).contains(Keywords::TRAMPLE));
    assert_eq!(savage.object_view(victim).damage, 3);
    assert_eq!(savage.object_view(collateral).damage, 1);
}

#[test]
fn cryptbreaker_pays_exact_discards_and_three_untapped_zombies() {
    let mut g = scenario(P);
    let source = emn(&mut g, P, "Cryptbreaker", Zone::Battlefield);
    let staged = put(&mut g, P, "Forest", Zone::Hand);
    let zombie = put(&mut g, P, "Wailing Ghoul", Zone::Battlefield);
    let other = put(&mut g, P, "Gravedigger", Zone::Battlefield);
    activate(&mut g, source, 0);
    pay_materials(&mut g, &[staged]);
    settle(&mut g);
    assert!(g.object_view(source).tapped);
    assert_eq!(g.object_view(staged).zone, Zone::Graveyard);
    let token = g.controlled_token_ids(P).next().unwrap();
    assert_eq!(g.object_view(token).name(), "Zombie Token");
    activate(&mut g, source, 1);
    let invalid = g.object_ref(source);
    reject(&mut g, Action::ChooseAdditionalCost { object: invalid });
    pay_materials(&mut g, &[zombie, other, token]);
    assert!(g.object_view(token).tapped);
    settle(&mut g);
    assert_eq!(g.hand_count(P), 1);
    assert_eq!(g.state.players[0].life, 19);
}

#[test]
fn dark_salvation_counts_the_target_players_zombies_after_creating_them() {
    let mut g = scenario(P);
    let spell = emn(&mut g, P, "Dark Salvation", Zone::Hand);
    put(&mut g, P.other(), "Wailing Ghoul", Zone::Battlefield);
    let victim = put(&mut g, P, "Shivan Dragon", Zone::Battlefield);
    let mut zero = g.clone();
    act(&mut zero, Action::AnnounceCast { card: spell });
    act(&mut zero, Action::ChooseX { value: 0 });
    choose_targets(
        &mut zero,
        &[Target::Player(P.other()), Target::Card(victim)],
    );
    act(
        &mut zero,
        Action::PayCosts {
            payment: [0, 0, 1, 0, 0, 0],
        },
    );
    settle(&mut zero);
    assert_eq!(token_count(&zero, P.other(), "Zombie Token"), 0);
    assert_eq!(stats(&zero, victim), (4, 4));

    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseX { value: 2 });
    choose_targets(&mut g, &[Target::Player(P.other()), Target::Card(victim)]);
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 1, 0, 0, 4],
        },
    );
    settle(&mut g);
    assert_eq!(token_count(&g, P.other(), "Zombie Token"), 2);
    assert_eq!(token_count(&g, P, "Zombie Token"), 0);
    assert_eq!(stats(&g, victim), (2, 2));
}

#[test]
fn furyblade_vampire_pumps_only_after_its_optional_discard() {
    let mut g = scenario(P);
    let vampire = emn(&mut g, P, "Furyblade Vampire", Zone::Battlefield);
    let material = put(&mut g, P, "Forest", Zone::Hand);
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    passes(&mut g);
    let mut declined = g.clone();
    choose(&mut declined, |action| {
        matches!(
            action,
            Action::FinishEffectChoice
                | Action::DeclineEffectPayment
                | Action::ChooseOptional { accept: false }
        )
    });
    settle(&mut declined);
    assert_eq!(stats(&declined, vampire), (1, 2));
    assert_eq!(declined.object_view(material).zone, Zone::Hand);
    if g.legal_actions()
        .contains(&Action::ChooseOptional { accept: true })
    {
        act(&mut g, Action::ChooseOptional { accept: true });
    }
    choose_card(&mut g, material);
    settle(&mut g);
    assert_eq!(stats(&g, vampire), (4, 2));
    assert_eq!(g.object_view(material).zone, Zone::Graveyard);
    assert!(g.keywords(vampire).contains(Keywords::TRAMPLE));
}

#[test]
fn graf_harvest_grants_menace_and_exiles_an_owned_graveyard_creature() {
    let mut g = scenario(P);
    let enchantment = emn(&mut g, P, "Graf Harvest", Zone::Battlefield);
    let ours = put(&mut g, P, "Wailing Ghoul", Zone::Battlefield);
    let theirs = put(&mut g, P.other(), "Wailing Ghoul", Zone::Battlefield);
    let material = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let wrong = put(&mut g, P, "Forest", Zone::Graveyard);
    assert!(g.keywords(ours).contains(Keywords::MENACE));
    assert!(!g.keywords(theirs).contains(Keywords::MENACE));
    activate(&mut g, enchantment, 0);
    let invalid = g.object_ref(wrong);
    reject(&mut g, Action::ChooseAdditionalCost { object: invalid });
    pay_materials(&mut g, &[material]);
    assert_eq!(g.object_view(material).zone, Zone::Exile);
    settle(&mut g);
    assert_eq!(token_count(&g, P, "Zombie Token"), 1);
}

#[test]
fn haunted_dead_returns_tapped_for_two_discards_and_creates_a_spirit() {
    let mut g = scenario(P);
    let source = emn(&mut g, P, "Haunted Dead", Zone::Graveyard);
    let a = put(&mut g, P, "Forest", Zone::Hand);
    let b = put(&mut g, P, "Island", Zone::Hand);
    activate(&mut g, source, 0);
    pay_materials(&mut g, &[a, b]);
    settle(&mut g);
    assert_eq!(g.object_view(a).zone, Zone::Graveyard);
    assert_eq!(g.object_view(b).zone, Zone::Graveyard);
    assert_eq!(g.object_view(source).zone, Zone::Battlefield);
    assert!(g.object_view(source).tapped);
    let spirit = g.controlled_token_ids(P).next().unwrap();
    assert_eq!(g.object_view(spirit).name(), "Spirit Token");
    assert_eq!(g.object_view(spirit).colors, 1);
    assert!(g.keywords(spirit).contains(Keywords::FLYING));
}

#[test]
fn nahiris_wrath_uses_paid_mana_value_and_independent_target_limit() {
    let mut g = scenario(P);
    let wrath = emn(&mut g, P, "Nahiri's Wrath", Zone::Hand);
    let first = put(&mut g, P, "Forest", Zone::Hand);
    let second = put(&mut g, P, "Divination", Zone::Hand);
    let a = put(&mut g, P.other(), "Serra Angel", Zone::Battlefield);
    let b = put(&mut g, P.other(), "Shivan Dragon", Zone::Battlefield);
    let extra = put(&mut g, P.other(), "Hill Giant", Zone::Battlefield);
    let mut zero = g.clone();
    act(&mut zero, Action::AnnounceCast { card: wrath });
    act(&mut zero, Action::ChooseX { value: 0 });
    choose_targets(&mut zero, &[]);
    pay_materials(&mut zero, &[]);
    settle(&mut zero);
    assert_eq!(zero.object_view(a).damage, 0);

    act(&mut g, Action::AnnounceCast { card: wrath });
    act(&mut g, Action::ChooseX { value: 2 });
    choose_targets(&mut g, &[Target::Card(a), Target::Card(b)]);
    pay_materials(&mut g, &[first, second]);
    settle(&mut g);
    assert_eq!(g.object_view(a).damage, 3);
    assert_eq!(g.object_view(b).damage, 3);
    assert_eq!(g.object_view(extra).damage, 0);
}

#[test]
fn noosegraf_mob_spends_an_entry_counter_for_each_cast() {
    let mut g = scenario(P);
    let mob = emn(&mut g, P, "Noosegraf Mob", Zone::Hand);
    cast(&mut g, mob, None);
    settle(&mut g);
    assert_eq!(g.counter_count(mob, CounterKind::PlusOne), 5);
    for player in [P, P.other()] {
        if g.actor() != Some(player) {
            act(&mut g, Action::Pass);
        }
        let spell = put(&mut g, player, "Shock", Zone::Hand);
        cast(&mut g, spell, Some(Target::Player(player.other())));
        settle(&mut g);
    }
    assert_eq!(g.counter_count(mob, CounterKind::PlusOne), 3);
    assert_eq!(token_count(&g, P, "Zombie Token"), 2);
}

#[test]
fn prying_questions_reveals_no_private_topdeck_choice_to_caster() {
    let mut g = scenario(P);
    let spell = emn(&mut g, P, "Prying Questions", Zone::Hand);
    let hidden = put(&mut g, P.other(), "Bear Cub", Zone::Hand);
    let spare = put(&mut g, P.other(), "Forest", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(P.other())));
    passes(&mut g);
    assert_eq!(g.actor(), Some(P.other()));
    assert!(g.observe(P).actions.is_empty());
    assert!(g.observe(P).objects.iter().all(|row| row.id != hidden));
    let choice = Action::Sacrifice {
        object: g.object_ref(hidden),
    };
    let index = g
        .legal_actions()
        .iter()
        .position(|action| *action == choice)
        .unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(P.other(), g.revision(), index).unwrap();
    let snapshot = g.snapshot();
    act(&mut g, choice.clone());
    assert_eq!(g.snapshot(), indexed.snapshot());
    g.restore(&snapshot).unwrap();
    act(&mut g, choice);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 17);
    assert_eq!(g.object_view(hidden).zone, Zone::Library);
    assert_eq!(g.state.players[1].library.last(), Some(&hidden));
    assert_eq!(
        g.observe(P.other()).known_library_top[P.other().index()]
            .unwrap()
            .object,
        g.object_ref(hidden)
    );
    assert!(g.observe(P).known_library_top[P.other().index()].is_none());
    assert_eq!(g.object_view(spare).zone, Zone::Hand);
}

#[test]
fn ruthless_disposal_pays_both_costs_and_affects_two_targets() {
    let mut g = scenario(P);
    let spell = emn(&mut g, P, "Ruthless Disposal", Zone::Hand);
    let material = put(&mut g, P, "Forest", Zone::Hand);
    let creature = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let survivor = put(&mut g, P.other(), "Seraph of the Suns", Zone::Battlefield);
    let unrelated = put(&mut g, P.other(), "Hill Giant", Zone::Battlefield);
    let mut no_material = g.clone();
    no_material.move_object(material, Zone::Graveyard);
    reject(&mut no_material, Action::AnnounceCast { card: spell });

    act(&mut g, Action::AnnounceCast { card: spell });
    choose_targets(&mut g, &[Target::Card(creature), Target::Card(survivor)]);
    act(&mut g, Action::BeginOrderedCosts);
    for (clause, material) in [
        (CastCostClause::Additional, Some(creature)),
        (
            CastCostClause::PrintedDiscard {
                name: None,
                selected: None,
            },
            Some(material),
        ),
        (CastCostClause::Mana, None),
    ] {
        let index = g
            .state
            .announcing
            .as_ref()
            .unwrap()
            .cast_costs
            .as_ref()
            .unwrap()
            .clauses
            .iter()
            .position(|row| !row.paid && row.clause == clause)
            .unwrap();
        act(
            &mut g,
            Action::ChooseCastCost {
                clause: index as u16,
            },
        );
        if let Some(material) = material {
            let object = g.object_ref(material);
            assert!(g.observe(P.other()).additional_cost.is_none());
            act(&mut g, Action::ChooseAdditionalCost { object });
        } else {
            pay(&mut g);
        }
    }
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(g.object_view(material).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(survivor).zone, Zone::Graveyard);
    assert_eq!(g.object_view(unrelated).zone, Zone::Battlefield);
}

#[test]
fn shreds_of_sanity_returns_each_type_and_exiles_its_own_spell() {
    let mut g = scenario(P);
    let spell = emn(&mut g, P, "Shreds of Sanity", Zone::Hand);
    let instant = put(&mut g, P, "Shock", Zone::Graveyard);
    let sorcery = put(&mut g, P, "Divination", Zone::Graveyard);
    announce(
        &mut g,
        spell,
        &[Target::Card(instant), Target::Card(sorcery)],
    );
    passes(&mut g);
    assert_eq!(g.object_view(instant).zone, Zone::Hand);
    assert_eq!(g.object_view(sorcery).zone, Zone::Hand);
    choose_card(&mut g, sorcery);
    settle(&mut g);
    assert_eq!(g.object_view(instant).zone, Zone::Hand);
    assert_eq!(g.object_view(sorcery).zone, Zone::Graveyard);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
}

#[test]
fn smoldering_werewolf_transforms_and_the_dreadwolf_deals_attack_damage() {
    let mut g = scenario(P);
    let source = emn(&mut g, P, "Smoldering Werewolf", Zone::Hand);
    let a = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, P.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut g, source, None);
    passes(&mut g);
    choose_targets(&mut g, &[Target::Card(a), Target::Card(b)]);
    settle(&mut g);
    assert_eq!(g.object_view(a).damage, 1);
    assert_eq!(g.object_view(b).damage, 1);
    let reference = g.object_ref(source);
    activate(&mut g, source, 0);
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 2, 0, 4],
        },
    );
    settle(&mut g);
    assert_eq!(g.object_ref(source), reference);
    assert_eq!(g.object_view(source).name(), "Erupting Dreadwolf");
    assert_eq!(stats(&g, source), (6, 4));
    g.state.objects[source as usize].summoning_sick = false;
    start_attackers(&mut g);
    attack(&mut g, source);
    target(&mut g, Target::Player(P.other()));
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
}

#[test]
fn spreading_flames_divides_the_exact_six_and_allows_zero_creatures() {
    let mut g = scenario(P);
    let spell = emn(&mut g, P, "Spreading Flames", Zone::Hand);
    let a = put(&mut g, P.other(), "Shivan Dragon", Zone::Battlefield);
    let b = put(&mut g, P.other(), "Shivan Dragon", Zone::Battlefield);
    let mut none = g.clone();
    announce(&mut none, spell, &[]);
    settle(&mut none);
    assert_eq!(none.object_view(a).damage, 0);
    act(&mut g, Action::AnnounceCast { card: spell });
    choose_targets(&mut g, &[Target::Card(a), Target::Card(b)]);
    reject(&mut g, Action::AllocateTargetAmount { amount: 6 });
    act(&mut g, Action::AllocateTargetAmount { amount: 4 });
    act(&mut g, Action::AllocateTargetAmount { amount: 2 });
    pay(&mut g);
    let mut blinked = g.clone();
    blinked.move_object(a, Zone::Exile);
    blinked.move_object(a, Zone::Battlefield);
    settle(&mut blinked);
    assert_eq!(blinked.object_view(a).damage, 0);
    assert_eq!(blinked.object_view(b).damage, 2);
    settle(&mut g);
    assert_eq!(g.object_view(a).damage, 4);
    assert_eq!(g.object_view(b).damage, 2);
}

#[test]
fn stromkirk_condemned_pumps_the_current_vampires_once() {
    let mut g = scenario(P);
    let source = emn(&mut g, P, "Stromkirk Condemned", Zone::Battlefield);
    let friend = put(&mut g, P, "Olivia's Dragoon", Zone::Battlefield);
    let opponent = put(&mut g, P.other(), "Olivia's Dragoon", Zone::Battlefield);
    let discard = put(&mut g, P, "Forest", Zone::Hand);
    put(&mut g, P, "Mountain", Zone::Hand);
    activate(&mut g, source, 0);
    pay_materials(&mut g, &[discard]);
    settle(&mut g);
    assert_eq!(stats(&g, source), (3, 3));
    assert_eq!(stats(&g, friend), (3, 3));
    assert_eq!(stats(&g, opponent), (2, 2));
    let later = put(&mut g, P, "Olivia's Dragoon", Zone::Battlefield);
    assert_eq!(stats(&g, later), (2, 2));
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
}

#[test]
fn stromkirk_occultist_madness_and_combat_grant_exact_public_play() {
    let mut g = scenario(P);
    let vampire = emn(&mut g, P, "Stromkirk Occultist", Zone::Hand);
    let top = put(&mut g, P, "Mountain", Zone::Library);
    madness_offer(&mut g, vampire, [0, 0, 0, 1, 0, 1], &[]);
    settle(&mut g);
    assert!(g.keywords(vampire).contains(Keywords::TRAMPLE));
    g.state.objects[vampire as usize].summoning_sick = false;
    start_attackers(&mut g);
    attack(&mut g, vampire);
    passes(&mut g);
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Exile);
    g.begin_step(Step::Main2);
    g.prepare_triggers();
    choose(
        &mut g,
        |action| matches!(action, Action::PlayLand { card } if *card == top),
    );
    assert_eq!(g.object_view(top).zone, Zone::Battlefield);
}

#[test]
fn voldaren_pariah_pays_three_other_creatures_and_opponent_sacrifices_three() {
    let mut g = scenario(P);
    let source = emn(&mut g, P, "Voldaren Pariah", Zone::Hand);
    madness_offer(&mut g, source, [0, 0, 3, 0, 0, 0], &[]);
    settle(&mut g);
    let allies = [(); 3].map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield));
    let opponents = [(); 4].map(|_| put(&mut g, P.other(), "Bear Cub", Zone::Battlefield));
    let before = g.object_ref(source);
    activate(&mut g, source, 0);
    reject(&mut g, Action::ChooseAdditionalCost { object: before });
    pay_materials(&mut g, &allies);
    passes(&mut g);
    target(&mut g, Target::Player(P.other()));
    passes(&mut g);
    assert_eq!(g.actor(), Some(P.other()));
    for &id in &opponents[..3] {
        choose_card(&mut g, id);
    }
    settle(&mut g);
    assert_eq!(g.object_ref(source), before);
    assert_eq!(g.object_view(source).name(), "Abolisher of Bloodlines");
    assert_eq!(stats(&g, source), (6, 5));
    assert!(g.keywords(source).contains(Keywords::FLYING));
    assert!(
        allies
            .iter()
            .chain(&opponents[..3])
            .all(|&id| g.object_view(id).zone == Zone::Graveyard)
    );
    assert_eq!(g.object_view(opponents[3]).zone, Zone::Battlefield);
}

#[test]
fn whispers_of_emrakul_discards_by_seed_at_each_delirium_boundary() {
    for delirium in [false, true] {
        let mut g = scenario(P);
        let spell = emn(&mut g, P, "Whispers of Emrakul", Zone::Hand);
        for name in ["Forest", "Bear Cub", "Shock"] {
            put(&mut g, P, name, Zone::Graveyard);
        }
        put(
            &mut g,
            P,
            if delirium {
                "Divination"
            } else {
                "Giant Growth"
            },
            Zone::Graveyard,
        );
        for name in ["Swamp", "Mountain", "Forest"] {
            put(&mut g, P.other(), name, Zone::Hand);
        }
        cast(&mut g, spell, Some(Target::Player(P.other())));
        let mut replay = g.clone();
        settle(&mut g);
        settle(&mut replay);
        assert_eq!(g.hand_count(P.other()), if delirium { 1 } else { 2 });
        assert_eq!(g.snapshot(), replay.snapshot());
    }
}

#[test]
fn liliana_the_last_hope_loyalty_and_emblem_use_current_zombies() {
    let mut g = scenario(P);
    let walker = emn(&mut g, P, "Liliana, the Last Hope", Zone::Hand);
    let victim = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    let recovery = put(&mut g, P, "Hill Giant", Zone::Library);
    put(&mut g, P, "Mountain", Zone::Library);
    put(&mut g, P, "Wailing Ghoul", Zone::Battlefield);
    put(&mut g, P, "Gravedigger", Zone::Battlefield);
    cast(&mut g, walker, None);
    settle(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 3);

    let mut up = g.clone();
    activate(&mut up, walker, 0);
    choose_targets(&mut up, &[Target::Card(victim)]);
    pay_if_pending(&mut up);
    settle(&mut up);
    assert_eq!(up.counter_count(walker, CounterKind::Loyalty), 4);
    assert_eq!(stats(&up, victim), (0, 1));

    let mut down = g.clone();
    activate(&mut down, walker, 1);
    pay_if_pending(&mut down);
    passes(&mut down);
    assert_eq!(down.object_view(recovery).zone, Zone::Graveyard);
    choose_card(&mut down, recovery);
    settle(&mut down);
    assert_eq!(down.object_view(recovery).zone, Zone::Hand);
    assert_eq!(down.counter_count(walker, CounterKind::Loyalty), 1);

    g.add_counter(walker, CounterKind::Loyalty, 4);
    activate(&mut g, walker, 2);
    pay_if_pending(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(walker).zone, Zone::Graveyard);
    g.begin_step(Step::End);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(token_count(&g, P, "Zombie Token"), 4);
}

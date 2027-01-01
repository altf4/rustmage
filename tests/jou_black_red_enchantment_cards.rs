use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P1;
const Q: Player = Player::P0;

fn play(g: &mut Game, p: Player, name: &str, target: Option<Target>) -> CardId {
    let card = put(g, p, name, Zone::Hand);
    cast(g, card, target);
    card
}

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn target(g: &mut Game, target: Target) {
    act(g, Action::ChooseTarget { target });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

fn step(g: &mut Game, step: Step) {
    g.begin_step(step);
    g.prepare_triggers();
}

#[test]
fn agent_must_target_a_player_and_exiles_even_late_arrivals_in_that_graveyard() {
    let mut g = scenario(P);
    let shield = put(&mut g, Q, "Leyline of Sanctity", Zone::Battlefield);
    let mine = put(&mut g, P, "Island", Zone::Graveyard);
    let theirs = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let agent = play(&mut g, P, "Agent of Erebos", None);
    passes(&mut g);
    assert_eq!(stats(&g, agent), (2, 2));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    reject(&mut g, Action::FinishTargets);
    target(&mut g, Target::Player(P));
    let late = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    settle(&mut g);
    for card in [mine, late] {
        assert_eq!(g.object_view(card).zone, Zone::Exile);
    }
    assert_eq!(g.object_view(theirs).zone, Zone::Graveyard);
    g.move_object(shield, Zone::Exile);
    play(&mut g, P, "Font of Vigor", None);
    passes(&mut g);
    target(&mut g, Target::Player(Q));
    settle(&mut g);
    assert_eq!(g.object_view(theirs).zone, Zone::Exile);
}

#[test]
fn doomwake_stacks_for_friendly_enchantment_entries_and_only_shrinks_present_enemies() {
    let mut g = scenario(P);
    let mine = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let first = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let giant = play(&mut g, P, "Doomwake Giant", None);
    settle(&mut g);
    assert_eq!(stats(&g, giant), (4, 6));
    assert_eq!(stats(&g, first), (1, 1));
    let second = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    assert_eq!(stats(&g, second), (3, 3));
    play(&mut g, P, "Flight", Some(Target::Card(first)));
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    assert_eq!(stats(&g, second), (2, 2));
    assert_eq!(stats(&g, mine), (2, 2));
    act(&mut g, Action::Pass);
    play(&mut g, Q, "Dictate of the Twin Gods", None);
    settle(&mut g);
    assert_eq!(stats(&g, second), (2, 2));
    g.finish_cleanup();
    assert_eq!(stats(&g, second), (3, 3));
}

#[test]
fn lampads_can_target_either_side_and_grants_survive_the_source_but_expire() {
    let mut g = scenario(P);
    let green = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let red = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let same = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let lampads = play(&mut g, P, "Dreadbringer Lampads", None);
    passes(&mut g);
    assert_eq!(stats(&g, lampads), (4, 2));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    target(&mut g, Target::Card(green));
    settle(&mut g);
    assert!(!g.can_block_pair(red, green));
    assert!(g.can_block_pair(same, green));
    play(&mut g, P, "Font of Vigor", None);
    passes(&mut g);
    target(&mut g, Target::Card(red));
    g.move_object(lampads, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.observe(P).self_granted_abilities.unwrap().len(), 2);
    assert!(!g.can_block_pair(red, green));
    g.finish_cleanup();
    assert!(g.observe(P).self_granted_abilities.is_none());
    assert!(g.can_block_pair(green, red));
}

#[test]
fn oreads_deals_one_on_entry_and_each_later_enchantment_can_hit_a_different_target() {
    let mut g = scenario(P);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let walker = put(&mut g, Q, "Ajani, Caller of the Pride", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 3);
    for (name, recipient) in [
        ("Forgeborn Oreads", Target::Player(Q)),
        ("Font of Vigor", Target::Card(enemy)),
        ("Font of Return", Target::Card(walker)),
    ] {
        let card = play(&mut g, P, name, None);
        passes(&mut g);
        if name == "Forgeborn Oreads" {
            assert_eq!(stats(&g, card), (4, 2));
        }
        target(&mut g, recipient);
        settle(&mut g);
    }
    assert_eq!(g.state.players[Q.index()].life, 19);
    assert_eq!(g.object_view(enemy).damage, 1);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 2);
}

#[test]
fn lamia_forces_the_opponent_to_choose_each_discard_without_exposing_their_hand() {
    let mut g = scenario(P);
    let mine = put(&mut g, P, "Forest", Zone::Hand);
    put(&mut g, Q, "Leyline of Sanctity", Zone::Battlefield);
    let first = put(&mut g, Q, "Bear Cub", Zone::Hand);
    let second = put(&mut g, Q, "Swamp", Zone::Hand);
    let lamia = play(&mut g, P, "Thoughtrender Lamia", None);
    passes(&mut g);
    assert_eq!(stats(&g, lamia), (5, 3));
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert!(!g.observe(P).known_hand.contains(&g.object_ref(first)));
    reject(&mut g, Action::Discard { card: mine });
    act(&mut g, Action::Discard { card: second });
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Hand);
    assert_eq!(g.object_view(second).zone, Zone::Graveyard);
    play(&mut g, P, "Font of Vigor", None);
    passes(&mut g);
    passes(&mut g);
    if g.legal_actions().contains(&Action::Discard { card: first }) {
        act(&mut g, Action::Discard { card: first });
    }
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    play(&mut g, P, "Font of Vigor", None);
    settle(&mut g);
    assert_eq!(g.object_view(mine).zone, Zone::Hand);
}

#[test]
fn master_of_the_feast_draws_for_the_opponent_only_on_its_controllers_upkeep() {
    let mut g = scenario(P);
    let demon = play(&mut g, P, "Master of the Feast", None);
    settle(&mut g);
    assert_eq!(stats(&g, demon), (5, 5));
    assert!(g.keywords(demon).contains(Keywords::FLYING));
    let drawn = put(&mut g, Q, "Island", Zone::Library);
    let mut other = g.clone();
    other.state.active = Q;
    step(&mut other, Step::Upkeep);
    assert!(other.state.stack.is_empty());
    step(&mut g, Step::Upkeep);
    assert_eq!(g.state.stack.len(), 1);
    g.move_object(demon, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(drawn).zone, Zone::Hand);
    assert!(!g.observe(P).known_hand.contains(&g.object_ref(drawn)));
    assert_eq!(g.state.players[Q.index()].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 0);
}

#[test]
fn dictate_of_erebos_flashes_in_before_two_deaths_and_each_sacrifice_is_chosen_by_the_opponent() {
    let mut g = scenario(P);
    let [mine, other] = ["Bear Cub", "Grizzly Bears"].map(|n| put(&mut g, P, n, Zone::Battlefield));
    let victims = [(); 3].map(|_| put(&mut g, Q, "Hill Giant", Zone::Battlefield));
    put(&mut g, Q, "Leyline of Sanctity", Zone::Battlefield);
    play(&mut g, P, "Rollick of Abandon", None);
    let enchantment = play(&mut g, P, "Dictate of Erebos", None);
    passes(&mut g);
    assert!(g.on_battlefield(enchantment));
    passes(&mut g);
    for card in [mine, other] {
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
    assert_eq!(g.state.ordering_triggers.len() + g.state.stack.len(), 2);
    if matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    let wrong = g.object_ref(enchantment);
    g.move_object(enchantment, Zone::Exile);
    for id in [victims[2], victims[0]] {
        passes(&mut g);
        assert_eq!(g.actor(), Some(Q));
        reject(&mut g, Action::Sacrifice { object: wrong });
        let object = g.object_ref(id);
        act(&mut g, Action::Sacrifice { object });
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    settle(&mut g);
    assert!(g.on_battlefield(victims[1]));
}

#[test]
fn twin_gods_doubles_an_opposing_spell_already_on_the_stack_and_damage_from_its_own_side() {
    let mut g = scenario(Q);
    let enemy = put(&mut g, Q, "Rotted Hulk", Zone::Battlefield);
    play(&mut g, Q, "Shock", Some(Target::Player(P)));
    act(&mut g, Action::Pass);
    let dictate = play(&mut g, P, "Dictate of the Twin Gods", None);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 16);
    act(&mut g, Action::Pass);
    play(&mut g, P, "Shock", Some(Target::Card(enemy)));
    settle(&mut g);
    assert_eq!(g.object_view(enemy).damage, 4);
    g.move_object(dictate, Zone::Graveyard);
    play(&mut g, Q, "Shock", Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 14);
}

#[test]
fn eidolon_checks_both_casters_and_includes_x_in_the_three_mana_threshold() {
    let mut g = scenario(P);
    let eidolon = play(&mut g, P, "Eidolon of the Great Revel", None);
    settle(&mut g);
    assert_eq!(stats(&g, eidolon), (2, 2));
    assert_eq!(g.state.players[P.index()].life, 20);
    for x in [2, 1] {
        let spell = put(&mut g, P, "Volcanic Geyser", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, Action::ChooseX { value: x });
        target(&mut g, Target::Player(Q));
        pay(&mut g);
        assert_eq!(g.state.stack.len(), if x == 1 { 2 } else { 1 });
        settle(&mut g);
        assert_eq!(
            g.state.players[P.index()].life,
            if x == 1 { 18 } else { 20 }
        );
    }
    act(&mut g, Action::Pass);
    play(&mut g, Q, "Shock", Some(Target::Card(eidolon)));
    passes(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 15);
    assert!(g.on_battlefield(eidolon));
    settle(&mut g);
    assert_eq!(g.object_view(eidolon).zone, Zone::Graveyard);
}

#[test]
fn bearer_destroys_all_current_permanents_at_the_next_end_step_even_after_its_card_leaves() {
    for late in [false, true] {
        let mut g = scenario(P);
        let giant = put(&mut g, Q, "Bearer of the Heavens", Zone::Battlefield);
        let land = put(&mut g, Q, "Swamp", Zone::Battlefield);
        let artifact = put(&mut g, P, "Darksteel Ingot", Zone::Battlefield);
        let enchantment = put(&mut g, P, "Font of Return", Zone::Battlefield);
        assert_eq!(stats(&g, giant), (10, 10));
        if late {
            step(&mut g, Step::End);
            g.state.players[P.index()].mana = [0, 0, 2, 0, 0, 1];
        }
        play(&mut g, P, "Murder", Some(Target::Card(giant)));
        settle(&mut g);
        assert!(g.on_battlefield(land));
        g.move_object(giant, Zone::Exile);
        if late {
            g.finish_cleanup();
            assert_eq!(g.state.active, Q);
            assert!(g.on_battlefield(land));
        }
        step(&mut g, Step::End);
        assert_eq!(g.state.stack.len(), 1);
        let newcomer = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        settle(&mut g);
        for id in [land, enchantment, newcomer] {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        assert!(g.on_battlefield(artifact));
    }
}

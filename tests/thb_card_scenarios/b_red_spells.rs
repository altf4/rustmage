//! One damage batch, distinct target filters and the two red Intervention modes.
use crate::support::*;
use crate::thb::{aim, branch, pay_card};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn walker(g: &mut Game, p: Player, loyalty: u64) -> CardId {
    let id = put(g, p, "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(id, CounterKind::Loyalty, loyalty);
    id
}

#[test]
fn fateful_end_damages_before_scry_and_skips_both_on_an_illegal_target() {
    let p = Player::P0;
    let mut g = scenario(p);
    let card = put(&mut g, p, "Fateful End", Zone::Hand);
    let creature = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let top = put(&mut g, p, "Island", Zone::Library);
    let mut stale = g.clone();
    cast(&mut stale, card, Some(Target::Card(creature)));
    stale.move_object(creature, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.top_library_card(p), Some(top));
    cast(&mut g, card, Some(Target::Player(p.other())));
    passes(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 17);
    assert_eq!(g.observe(p).library_choice.unwrap().remaining.len(), 1);
    branch(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].library[0], top);
}

#[test]
fn final_flare_needs_a_creature_or_enchantment_sacrifice_before_damage() {
    let p = Player::P1;
    let mut g = scenario(p);
    let target = put(&mut g, p.other(), "Colossal Dreadmaw", Zone::Battlefield);
    let artifact = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    let card = put(&mut g, p, "Final Flare", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card });
    let creature = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let enchantment = put(&mut g, p, "Doubling Season", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    aim(&mut g, Target::Card(target));
    for invalid in [artifact, target] {
        let object = g.object_ref(invalid);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    for id in [enchantment, creature] {
        let mut child = g.clone();
        pay_card(&mut child, id);
        pay(&mut child);
        assert_eq!(child.object_view(id).zone, Zone::Graveyard);
        assert_eq!(child.object_view(target).damage, 0);
        settle(&mut child);
        assert_eq!(child.object_view(target).damage, 5);
    }
}

#[test]
fn portent_untaps_and_borrows_then_infuriate_and_control_expire_together() {
    let p = Player::P0;
    let mut g = scenario(p);
    let target = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.state.objects[target as usize].tapped = true;
    let spell = put(&mut g, p, "Portent of Betrayal", Zone::Hand);
    let top = put(&mut g, p, "Plains", Zone::Library);
    cast(&mut g, spell, Some(Target::Card(target)));
    passes(&mut g);
    let v = g.object_view(target);
    assert_eq!(v.controller, p);
    assert!(!v.tapped && v.keywords.contains(Keywords::HASTE));
    branch(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut g);
    assert_eq!(g.top_library_card(p), Some(top));
    let boost = put(&mut g, p, "Infuriate", Zone::Hand);
    cast(&mut g, boost, Some(Target::Card(target)));
    settle(&mut g);
    assert_eq!(stats(&g, target), (5, 4));
    g.state.step = Step::End;
    passes(&mut g);
    assert_eq!(g.object_view(target).controller, p.other());
    assert!(!g.keywords(target).contains(Keywords::HASTE));
    assert_eq!(stats(&g, target), (2, 2));
}

fn intervention(g: &mut Game, p: Player, mode: u16, value: u32) {
    let card = put(g, p, "Purphoros's Intervention", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, value];
    act(g, Action::AnnounceCast { card });
    branch(g, Action::ChooseMode { mode });
    branch(g, Action::ChooseX { value });
}

#[test]
fn purphoross_intervention_creates_even_a_zero_power_elemental_and_sacrifices_it() {
    let p = Player::P1;
    for value in [0, 4] {
        let mut g = scenario(p);
        intervention(&mut g, p, 0, value);
        pay(&mut g);
        settle(&mut g);
        let id = g.controlled_token_ids(p).next().unwrap();
        let token = g.object_view(id);
        assert_eq!(
            (token.colors, token.power, token.toughness),
            (8, i128::from(value), 1)
        );
        assert!(token.has_subtype("Elemental"));
        assert!(
            token
                .keywords
                .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
        );
        g.state.step = Step::Main2;
        passes(&mut g);
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
        assert_eq!(g.controlled_token_ids(p).count(), 0);
    }
}

#[test]
fn purphoross_intervention_doubles_x_to_a_creature_or_planeswalker_only() {
    let p = Player::P0;
    let mut g = scenario(p);
    let body = put(&mut g, p.other(), "Colossal Dreadmaw", Zone::Battlefield);
    let walker = walker(&mut g, p, 5);
    intervention(&mut g, p, 1, 2);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    for id in [body, walker] {
        let mut child = g.clone();
        aim(&mut child, Target::Card(id));
        pay(&mut child);
        settle(&mut child);
        assert_eq!(
            child.counter_count(walker, CounterKind::Loyalty),
            if id == walker { 1 } else { 5 }
        );
        assert_eq!(
            child.object_view(body).damage,
            if id == body { 4 } else { 0 }
        );
    }
}

#[test]
fn storms_wrath_damages_all_creatures_and_planeswalkers_but_neither_player() {
    let p = Player::P1;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Colossal Dreadmaw", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let walker = walker(&mut g, p.other(), 5);
    let spell = put(&mut g, p, "Storm's Wrath", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.object_view(own).damage, 4);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 1);
    for player in &g.state.players {
        assert_eq!(player.life, 20);
    }
}

#[test]
fn underworld_fires_exiles_only_actual_damage_recipients_until_cleanup() {
    let p = Player::P0;
    let mut g = scenario(p);
    let lethal = put(&mut g, p, "Goblin Piker", Zone::Battlefield);
    let survivor = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let shielded = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.add_counter(shielded, CounterKind::Shield, 1);
    let walker = walker(&mut g, p.other(), 1);
    let spell = put(&mut g, p, "Underworld Fires", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    for id in [lethal, walker] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.object_view(survivor).damage, 1);
    assert_eq!(g.object_view(shielded).damage, 0);
    assert_eq!(g.counter_count(shielded, CounterKind::Shield), 0);
    let mut later = g.clone();
    later.state.step = Step::End;
    passes(&mut later);
    for (game, expected) in [(&mut g, Zone::Exile), (&mut later, Zone::Graveyard)] {
        let caster = game.actor().unwrap();
        game.state.players[caster.index()].mana = [8; 6];
        let kill = put(game, caster, "Murder", Zone::Hand);
        cast(game, kill, Some(Target::Card(survivor)));
        settle(game);
        assert_eq!(game.object_view(survivor).zone, expected);
    }
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(shielded)));
    settle(&mut g);
    assert_eq!(g.object_view(shielded).zone, Zone::Graveyard);
}

#[test]
fn wrap_in_flames_allows_zero_or_three_and_stops_blocks_even_if_damage_was_prevented() {
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let ids = [(); 4].map(|_| put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield));
    g.add_counter(ids[0], CounterKind::Shield, 1);
    let card = put(&mut g, p, "Wrap in Flames", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    let mut empty = g.clone();
    branch(&mut empty, Action::FinishTargets);
    pay(&mut empty);
    settle(&mut empty);
    assert!(ids.iter().all(|&id| empty.object_view(id).damage == 0));
    for &id in &ids[..3] {
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ids[3]),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    settle(&mut g);
    assert_eq!(ids.map(|id| g.object_view(id).damage), [0, 1, 1, 0]);
    g.begin_step(Step::BeginCombat);
    passes(&mut g);
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    for &blocker in &ids[..3] {
        reject(&mut g, Action::Block { attacker, blocker });
    }
    branch(
        &mut g,
        Action::Block {
            attacker,
            blocker: ids[3],
        },
    );
}

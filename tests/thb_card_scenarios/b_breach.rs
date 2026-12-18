//! Real graveyard cards with printed and granted escape costs.
use crate::support::*;
use crate::thb::{aim, branch, escape_action, pay_escape};
use rustmage as _;
use rustmage_core::engine::*;

#[test]
fn cling_to_dust_distinguishes_creature_noncreature_and_spent_targets() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Cling to Dust", Zone::Hand);
    let creature = put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
    g.state.active = p.other();
    cast(&mut g, spell, Some(Target::Card(creature)));
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Exile);
    assert_eq!(g.state.players[p.index()].life, 23);
    assert_eq!(g.hand_count(p), 0);
    let land = put(&mut g, p, "Swamp", Zone::Graveyard);
    let fuel = [(); 5].map(|_| put(&mut g, p, "Forest", Zone::Graveyard));
    g.state.priority = p;
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 3];
    let escape = escape_action(&g, spell, None);
    branch(&mut g, escape);
    for target in [land, fuel[0]] {
        let mut child = g.clone();
        aim(&mut child, Target::Card(target));
        pay_escape(&mut child, &fuel);
        settle(&mut child);
        assert_eq!(child.object_view(target).zone, Zone::Exile);
        assert_eq!(child.state.players[p.index()].life, 23);
        assert_eq!(child.state.players[p.index()].mana, [0; 6]);
        assert_eq!(child.hand_count(p), usize::from(target == land));
        assert_eq!(child.object_view(spell).zone, Zone::Graveyard);
    }
}

#[test]
fn fruit_of_tizerus_can_escape_for_either_price_and_target_either_player() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Fruit of Tizerus", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(p)));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 18);
    let breach = put(&mut g, p, "Underworld Breach", Zone::Hand);
    cast(&mut g, breach, None);
    settle(&mut g);
    let fuel = [(); 3].map(|_| put(&mut g, p, "Mountain", Zone::Graveyard));
    let foreign = put(&mut g, p.other(), "Shock", Zone::Graveyard);
    for invalid in [foreign, fuel[0]] {
        let escape = escape_action(&g, invalid, Some(3));
        reject(&mut g, escape);
    }
    for (grant, generic) in [(None, 3), (Some(3), 0)] {
        let mut child = g.clone();
        child.state.players[p.index()].mana = [0, 0, 1, 0, 0, generic];
        if grant.is_some() {
            let printed = escape_action(&child, spell, None);
            reject(&mut child, printed);
        }
        let escape = escape_action(&child, spell, grant);
        branch(&mut child, escape);
        aim(&mut child, Target::Player(p.other()));
        pay_escape(&mut child, &fuel);
        settle(&mut child);
        assert_eq!(child.state.players[p.index()].mana, [0; 6]);
        assert_eq!(child.state.players[p.other().index()].life, 18);
        assert_eq!(child.object_view(spell).zone, Zone::Graveyard);
        assert!(
            fuel.iter()
                .all(|&id| child.object_view(id).zone == Zone::Exile)
        );
    }
}

#[test]
fn breach_changes_the_last_rise_from_the_wreck_group_until_either_end_step() {
    let p = Player::P1;
    for (name, body, active) in [
        ("Nyxborn Marauder", (4, 3), p),
        ("Nyxborn Brute", (7, 3), p.other()),
    ] {
        let mut g = scenario(p);
        let creature = put(&mut g, p, name, Zone::Graveyard);
        let rise = put(&mut g, p, "Rise from the Wreck", Zone::Hand);
        let breach = put(&mut g, p, "Underworld Breach", Zone::Hand);
        cast(&mut g, breach, None);
        settle(&mut g);
        let escape = escape_action(&g, creature, Some(3));
        reject(&mut g, escape); // Too few cards, but the grant still applies.
        let last_group = |g: &mut Game| {
            act(g, Action::AnnounceCast { card: rise });
            // Skip the ordinary creature group. Mount and Vehicle have no candidates.
            act(g, Action::FinishTargets);
        };
        let pick = Action::ChooseTarget {
            target: Target::Card(creature),
        };
        let mut locked = g.clone();
        last_group(&mut locked);
        reject(&mut locked, pick.clone());
        g.state.active = active;
        g.state.priority = active;
        g.state.step = Step::Main2;
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        settle(&mut g);
        assert_eq!(g.object_view(breach).zone, Zone::Graveyard);
        g.state.active = p;
        g.state.priority = p;
        g.state.step = Step::Main1;
        g.state.players[p.index()].mana = [8; 6];
        last_group(&mut g);
        branch(&mut g, pick);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(creature).zone, Zone::Hand);
        cast(&mut g, creature, None);
        settle(&mut g);
        assert_eq!(stats(&g, creature), body);
        assert_eq!(g.object_view(creature).kinds, 33);
        assert!(!g.object_has_rules_abilities(creature));
    }
}

//! Layer-three words on an Aura are independent of its host and its own color.
use crate::{
    activation,
    dgm_text_engine::{change, rules},
    forks::{aim, branch},
    pay_if_pending,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn replace_color(g: &mut Game, id: CardId, from: ChoiceColor, to: ChoiceColor) {
    change(g, id);
    branch(g, Action::ReplaceColorWord { from, to });
}

fn enchant(g: &mut Game, name: &str, host: CardId) -> CardId {
    let aura = put(g, P, name, Zone::Hand);
    cast(g, aura, Some(Target::Card(host)));
    settle(g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(host)));
    aura
}

#[test]
fn awaken_checks_the_changed_land_word_and_applies_the_changed_giant_color() {
    let _rules = rules();
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Blood Crypt", Zone::Battlefield);
    let aura = enchant(&mut g, "Awaken the Ancient", host);
    replace_color(&mut g, aura, ChoiceColor::Red, ChoiceColor::Blue);
    assert_eq!(g.object_view(host).colors, colors::BLUE);
    assert_eq!(g.object_view(aura).colors, colors::RED);
    assert!(g.has_subtype(host, "Giant"));
    assert!(g.keywords(host).contains(Keywords::HASTE));
    change(&mut g, aura);
    let mut other = g.clone();
    branch(
        &mut other,
        Action::ReplaceLandWord {
            from: BasicLandType::Mountain,
            to: BasicLandType::Swamp,
        },
    );
    assert_eq!(
        other.object_view(aura).attached_to,
        Some(other.object_ref(host))
    );
    assert_eq!(stats(&other, host), (7, 7));
    branch(
        &mut g,
        Action::ReplaceLandWord {
            from: BasicLandType::Mountain,
            to: BasicLandType::Forest,
        },
    );
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(g.object_view(host).kinds, LAND_KIND);
    assert_eq!(g.object_view(host).colors, 0);
    assert!(!g.has_subtype(host, "Giant"));
}

#[test]
fn fish_color_reads_only_its_aura_and_reverts_at_cleanup() {
    let _rules = rules();
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let aura = enchant(&mut g, "Ichthyomorphosis", host);
    replace_color(&mut g, host, ChoiceColor::Blue, ChoiceColor::Black);
    assert_eq!(g.object_view(host).colors, colors::BLUE);
    replace_color(&mut g, aura, ChoiceColor::Blue, ChoiceColor::White);
    assert_eq!(g.object_view(host).colors, colors::WHITE);
    assert!(g.has_subtype(host, "Fish"));
    assert_eq!(stats(&g, host), (0, 1));
    g.state.step = Step::Cleanup;
    g.finish_cleanup();
    assert_eq!(g.object_view(host).colors, colors::BLUE);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(host)));
}

#[test]
fn enchant_restrictions_recheck_included_and_excluded_colors_at_state_based_actions() {
    use ChoiceColor::*;
    let _rules = rules();
    for (name, from, to, keep) in [
        ("Encase in Ice", Green, Blue, true),
        ("Encase in Ice", Red, Blue, false),
        ("Call to Serve", Black, Green, true),
        ("Call to Serve", Black, Red, false),
    ] {
        let mut g = scenario(P);
        let host = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let aura = enchant(&mut g, name, host);
        replace_color(&mut g, aura, from, to);
        assert_eq!(g.object_view(host).colors, colors::RED);
        if keep {
            assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(host)));
        } else {
            assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
            assert!(!g.keywords(host).contains(Keywords::FLYING));
        }
    }
}

#[test]
fn unctus_adds_the_changed_color_and_keeps_the_printed_phyrexian_symbol() {
    let _rules = rules();
    let mut g = scenario(P);
    let source = put(&mut g, P, "Unctus, Grand Metatect", Zone::Battlefield);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    replace_color(&mut g, source, ChoiceColor::Blue, ChoiceColor::Red);
    g.state.players[0].mana = [0, 1, 0, 0, 0, 0];
    branch(&mut g, activation(source, 0));
    let targeted = matches!(g.state.pending, Pending::Targets { .. });
    if targeted {
        aim(&mut g, Target::Card(bear));
    }
    let cost = g
        .observe(P)
        .cost_choices
        .iter()
        .find(|c| c.activation_route == Some(ActivationCostRoute::Printed))
        .unwrap()
        .index;
    branch(&mut g, Action::ChooseActivationCost { cost });
    if !targeted {
        aim(&mut g, Target::Card(bear));
    }
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.state.players[0].life, 20);
    assert_eq!(g.object_view(bear).colors, colors::GREEN | colors::RED);
    assert_eq!(g.object_view(bear).kinds, CREATURE_KIND | ARTIFACT_KIND);
    assert_eq!(stats(&g, bear), (3, 3));
    g.tap_objects(&[bear]);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
}

#[test]
fn the_reanimated_zombies_added_color_is_fixed_when_the_ability_resolves() {
    let _rules = rules();
    let mut g = scenario(P);
    let walker = put(&mut g, P, "Liliana, Death's Majesty", Zone::Hand);
    cast(&mut g, walker, None);
    settle(&mut g);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Graveyard);
    replace_color(&mut g, walker, ChoiceColor::Black, ChoiceColor::Blue);
    branch(&mut g, activation(walker, 1));
    aim(&mut g, Target::Card(bear));
    pay_if_pending(&mut g);
    settle(&mut g);
    assert!(g.has_subtype(bear, "Zombie"));
    assert_eq!(g.object_view(bear).colors, colors::GREEN | colors::BLUE);
    g.state.step = Step::Cleanup;
    g.finish_cleanup();
    assert_eq!(g.object_view(bear).colors, colors::GREEN | colors::BLUE);
}

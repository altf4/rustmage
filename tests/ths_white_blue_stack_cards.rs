//! A spell's current characteristics and controller govern the stack interaction.
use crate::{
    forks::{aim, branch},
    passes,
    support::*,
    ths_white_blue_devotion_cards::activation,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

fn spell(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Spell(id),
    }
}

#[test]
fn gainsay_counters_a_multicolored_blue_spell_but_a_blue_ability_does_not_supply_color() {
    let mut g = scenario(Q);
    let artifact = put(&mut g, Q, "Aether Spellbomb", Hand);
    let blue = put(&mut g, Q, "Horizon Chimera", Hand);
    let counter = put(&mut g, P, "Gainsay", Hand);
    cast(&mut g, artifact, None);
    cast(&mut g, blue, None);
    act(&mut g, Action::Pass);
    g.state.players[0].mana = [0, 1, 0, 0, 0, 1];
    act(&mut g, Action::AnnounceCast { card: counter });
    reject(&mut g, spell(artifact));
    aim(&mut g, Target::Spell(blue));
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.object_view(blue).zone, Graveyard);
    assert!(g.on_battlefield(artifact));
    assert_eq!(g.object_view(counter).zone, Graveyard);
}

#[test]
fn swan_song_gives_the_spells_controller_a_plain_flying_bird_even_if_uncounterable() {
    for (name, uncounterable) in [
        ("Nyx-Fleece Ram", false),
        ("Glorious Anthem", false),
        ("Divination", false),
        ("Jump", false),
        ("Heated Debate", true),
    ] {
        let mut g = scenario(Q);
        let victim = put(&mut g, P, "Hill Giant", Battlefield);
        let original = put(&mut g, Q, name, Hand);
        let creature = put(&mut g, Q, "Breaching Hippocamp", Hand);
        let song = put(&mut g, P, "Swan Song", Hand);
        let target = matches!(name, "Jump" | "Heated Debate").then_some(Target::Card(victim));
        cast(&mut g, original, target);
        cast(&mut g, creature, None);
        act(&mut g, Action::Pass);
        g.state.players[0].mana = [0, 1, 0, 0, 0, 0];
        act(&mut g, Action::AnnounceCast { card: song });
        reject(&mut g, spell(creature));
        aim(&mut g, Target::Spell(original));
        pay(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        assert_eq!(
            g.state.stack.len(),
            if uncounterable { 2 } else { 1 },
            "{name}"
        );
        assert_eq!(
            g.object_view(original).zone,
            if uncounterable {
                Zone::Stack
            } else {
                Graveyard
            }
        );
        assert_eq!(g.controlled_token_ids(P).count(), 0);
        assert_eq!(g.controlled_token_ids(Q).count(), 1);
        let bird = g.controlled_token_ids(Q).next().unwrap();
        let t = g.object_view(bird);
        assert!(t.has_subtype("Bird") && !t.tapped);
        assert_eq!(
            (t.power, t.toughness, t.colors, t.kinds),
            (2, 2, colors::BLUE, CREATURE_KIND)
        );
        assert_eq!(g.keywords(bird), Keywords::FLYING);
    }
}

#[test]
fn swan_song_cannot_compensate_for_a_spell_already_countered() {
    let mut g = scenario(Q);
    let original = put(&mut g, Q, "Divination", Hand);
    cast(&mut g, original, None);
    act(&mut g, Action::Pass);
    for name in ["Swan Song", "Gainsay"] {
        let response = put(&mut g, P, name, Hand);
        cast(&mut g, response, Some(Target::Spell(original)));
    }
    settle(&mut g);
    assert_eq!(g.object_view(original).zone, Graveyard);
    assert_eq!(g.controlled_token_ids(Q).count(), 0);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
}

#[test]
fn meletis_charlatan_lets_the_instant_controller_retarget_without_casting_again() {
    let mut g = scenario(Q);
    let wizard = put(&mut g, P, "Meletis Charlatan", Battlefield);
    let creature = put(&mut g, Q, "Bear Cub", Hand);
    let original = put(&mut g, Q, "Shock", Hand);
    assert_eq!(stats(&g, wizard), (2, 3));
    cast(&mut g, creature, None);
    cast(&mut g, original, Some(Target::Player(P)));
    act(&mut g, Action::Pass);
    g.state.players[0].mana = [0, 1, 0, 0, 0, 2];
    act(&mut g, activation(wizard, 0));
    reject(&mut g, spell(creature));
    aim(&mut g, Target::Spell(original));
    pay(&mut g);
    assert!(g.object_view(wizard).tapped);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    for change in [false, true] {
        let mut trial = g.clone();
        if change {
            branch(
                &mut trial,
                Action::SetStackTarget {
                    index: 0,
                    target: Target::Player(Q),
                },
            );
        }
        branch(&mut trial, Action::FinishStackTargets);
        assert_eq!(trial.state.stack.len(), 3);
        assert!(trial.state.stack.last().unwrap().is_copy);
        assert!(trial.state.stack.iter().all(|item| item.controller == Q));
        assert_eq!(trial.state.players[1].spells_cast_this_turn, 2);
        settle(&mut trial);
        assert_eq!(trial.state.players[0].life, if change { 18 } else { 16 });
        assert_eq!(trial.state.players[1].life, if change { 18 } else { 20 });
    }
}

#[test]
fn charlatans_sorcery_copy_follows_the_live_spell_controller_after_the_wizard_leaves() {
    let mut g = scenario(P);
    let wizard = put(&mut g, P, "Meletis Charlatan", Battlefield);
    let draw = put(&mut g, P, "Divination", Hand);
    cast(&mut g, draw, None);
    act(&mut g, activation(wizard, 0));
    aim(&mut g, Target::Spell(draw));
    pay(&mut g);
    g.change_controller(g.object_ref(draw), Q);
    g.move_object(wizard, Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 4);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!(g.state.players[1].spells_cast_this_turn, 0);
}

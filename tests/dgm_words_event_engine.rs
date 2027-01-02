//! Project the observer's words only. Event source colors are facts about the
//! spell or permanent, including across damage and life replacements.
use crate::{
    dgm_text_engine::{change, rules},
    flows,
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

fn replace(g: &mut Game, source: CardId, from: ChoiceColor, to: ChoiceColor) {
    change(g, source);
    branch(g, Action::ReplaceColorWord { from, to });
}

#[test]
fn a_changed_blocker_restriction_accepts_the_new_color_and_still_accepts_artifacts() {
    let _rules = rules();
    let mut g = scenario(P);
    let mage = put(&mut g, P, "Firefright Mage", Battlefield);
    let attacker = put(&mut g, P, "Grizzly Bears", Battlefield);
    let red = put(&mut g, Q, "Goblin Piker", Battlefield);
    let green = put(&mut g, Q, "Bear Cub", Battlefield);
    let artifact = put(&mut g, Q, "Ornithopter", Battlefield);
    let discard = put(&mut g, P, "Island", Hand);
    replace(&mut g, mage, ChoiceColor::Red, ChoiceColor::Green);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 1];
    flows::announce_activation(&mut g, mage, 0);
    flows::choose_targets(&mut g, &[Target::Card(attacker)]);
    let object = g.object_ref(discard);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(discard).zone, Graveyard);
    flows::attack(&mut g, attacker);
    flows::advance(&mut g, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut g,
        Action::Block {
            attacker,
            blocker: red,
        },
    );
    for blocker in [green, artifact] {
        branch(&mut g, Action::Block { attacker, blocker });
    }
}

#[test]
fn spell_lifelink_and_direct_life_gain_use_the_current_word_of_the_observer() {
    let _rules = rules();
    let mut g = scenario(P);
    let observer = put(&mut g, P, "Firesong and Sunspeaker", Battlefield);
    replace(&mut g, observer, ChoiceColor::White, ChoiceColor::Red);
    let gain = put(&mut g, P, "Revitalize", Hand);
    cast(&mut g, gain, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 23);
    let red = put(&mut g, P, "Lava Axe", Hand);
    cast(&mut g, red, Some(Target::Player(Q)));
    passes(&mut g);
    assert_eq!(g.state.players[0].life, 28);
    assert_eq!(g.state.pending, Pending::Targets { player: P });
    aim(&mut g, Target::Player(Q));
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 12);
}

#[test]
fn a_color_damage_bonus_changes_its_matching_sources_without_recoloring_the_spells() {
    let _rules = rules();
    for (provider, bonus) in [("Torbran, Thane of Red Fell", 2), ("Mechanized Warfare", 1)] {
        let mut g = scenario(P);
        let observer = put(&mut g, P, provider, Battlefield);
        replace(&mut g, observer, ChoiceColor::Red, ChoiceColor::Black);
        let red = put(&mut g, P, "Lava Axe", Hand);
        cast(&mut g, red, Some(Target::Player(Q)));
        settle(&mut g);
        assert_eq!(g.state.players[1].life, 15);
        let black = put(&mut g, P, "Sorin's Thirst", Hand);
        let other = put(&mut g, Q, "Colossal Dreadmaw", Battlefield);
        cast(&mut g, black, Some(Target::Card(other)));
        settle(&mut g);
        assert_eq!(g.object_view(other).damage, 2 + bonus);
    }
}

#[test]
fn an_attack_observer_follows_the_new_color_among_the_declared_attackers() {
    let _rules = rules();
    let mut g = scenario(P);
    let queen = put(&mut g, P, "Linden, the Steadfast Queen", Battlefield);
    let blue = put(&mut g, P, "Wind Drake", Battlefield);
    replace(&mut g, queen, ChoiceColor::White, ChoiceColor::Blue);
    let mut unchanged = g.clone();
    flows::attack(&mut unchanged, queen);
    assert!(unchanged.state.stack.is_empty());
    flows::attack(&mut g, blue);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 21);
}

#[test]
fn a_block_pair_trigger_reads_the_changed_color_of_the_blocker_it_requires() {
    let _rules = rules();
    for (name, expected) in [("Wind Drake", Graveyard), ("Serra Angel", Battlefield)] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, "Phyrexian Slayer", Battlefield);
        let blocker = put(&mut g, Q, name, Battlefield);
        replace(&mut g, attacker, ChoiceColor::White, ChoiceColor::Blue);
        flows::attack(&mut g, attacker);
        flows::advance(&mut g, |g| g.state.pending == Pending::Blockers);
        act(&mut g, Action::Block { attacker, blocker });
        branch(&mut g, Action::FinishBlockers);
        settle(&mut g);
        assert_eq!(g.object_view(blocker).zone, expected);
    }
}

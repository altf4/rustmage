//! A private library order and a spell copy whose chooser is not the ability controller.
use crate::{forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use Zone::{Exile, Graveyard, Hand, Library};
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const ORDER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(4, TargetRule::in_your_graveyard(0)),
        &[Instruction::PutOwnGraveyardTargetsOnBottom],
    ),
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(INSTANT_OR_SORCERY)),
        &[Instruction::TargetControllerCopiesSpell { group: 0 }],
    ),
    ..CardRules::EMPTY
};

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn bottom_order_preserves_known_top_and_moves_only_the_surviving_targets() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &ORDER)]);
    for count in 0..=4 {
        let mut g = scenario(P);
        let [a, b, c, d] = ["Bear Cub", "Mountain", "Opt", "Mind Stone"]
            .map(|name| put(&mut g, P, name, Graveyard));
        let spell = put(&mut g, P, "Shock", Hand);
        let library = g.state.players[0].library.clone();
        let top = g.object_ref(*library.last().unwrap());
        g.remember_private_library_top(P, Q, top);
        let targets = [a, b, c, d].map(Target::Card);
        announce(&mut g, spell, &targets[..count]);
        let mut stale = g.clone();
        for &id in &[a, b, c, d][..count] {
            stale.move_object(id, Exile);
            stale.move_object(id, Graveyard);
        }
        settle(&mut stale);
        assert_eq!(stale.state.players[0].library, library);
        if count == 4 {
            g.move_object(c, Exile);
            g.move_object(c, Graveyard);
        }
        pass_pair(&mut g);
        let selected: Vec<_> = [a, b, c, d][..count]
            .iter()
            .rev()
            .copied()
            .filter(|id| count != 4 || *id != c)
            .collect();
        if selected.len() > 1 {
            let mut alt = g.clone();
            let opponent = |game: &Game| serde_json::to_value(game.observe(Q)).unwrap();
            let choose = |game: &mut Game, id| {
                assert!(game.observe(Q).effect_choice.is_none());
                let object = game.object_ref(id);
                branch(game, Action::ChooseEffectObject { object });
            };
            if count == 4 {
                let object = g.object_ref(c);
                reject(&mut g, Action::ChooseEffectObject { object });
            }
            for (&first, &last) in selected.iter().zip(selected.iter().rev()) {
                choose(&mut g, first);
                choose(&mut alt, last);
                assert_eq!(opponent(&g), opponent(&alt));
            }
            assert_ne!(g.state.players[0].library, alt.state.players[0].library);
        }
        settle(&mut g);
        let expected: Vec<_> = selected
            .iter()
            .rev()
            .chain(library.iter())
            .copied()
            .collect();
        assert_eq!(g.state.players[0].library.as_slice(), expected.as_slice());
        assert_eq!(g.private_library_top(Q, P), Some(top));
    }
}

#[test]
fn bottom_order_exposes_the_first_draw_only_to_the_chooser_when_the_library_was_empty() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &ORDER)]);
    let mut g = scenario(P);
    for id in g.state.players[0].library.clone() {
        g.move_object(id, Exile);
    }
    let spell = put(&mut g, P, "Shock", Hand);
    let cards =
        ["Bear Cub", "Island", "Swamp", "Mountain"].map(|name| put(&mut g, P, name, Graveyard));
    announce(&mut g, spell, &cards.map(Target::Card));
    pass_pair(&mut g);
    let order = [cards[2], cards[0], cards[3], cards[1]];
    for id in order {
        let object = g.object_ref(id);
        branch(&mut g, Action::ChooseEffectObject { object });
    }
    settle(&mut g);
    assert_eq!(g.private_library_top(P, P), Some(g.object_ref(order[0])));
    assert!(g.private_library_top(Q, P).is_none());
    for card in order {
        assert_eq!(g.state.players[0].library.last(), Some(&card));
        g.move_object(card, Hand);
    }
}

#[test]
fn original_spell_controller_can_keep_or_change_targets_without_casting_again() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &COPY)]);
    let mut g = scenario(P);
    let shock = put(&mut g, P, "Shock", Hand);
    let copy = put(&mut g, Q, "Opt", Hand);
    cast(&mut g, shock, Some(Target::Player(Q)));
    act(&mut g, Action::Pass);
    cast(&mut g, copy, Some(Target::Spell(shock)));
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(P));
    for retarget in [false, true] {
        let mut trial = g.clone();
        if retarget {
            branch(
                &mut trial,
                Action::SetStackTarget {
                    index: 0,
                    target: Target::Player(P),
                },
            );
        }
        branch(&mut trial, Action::FinishStackTargets);
        assert_eq!(trial.state.stack.len(), 2);
        assert!(trial.state.stack.iter().all(|item| item.controller == P));
        assert!(
            trial
                .state
                .players
                .iter()
                .all(|p| p.spells_cast_this_turn == 1)
        );
        settle(&mut trial);
        assert_eq!(trial.state.players[0].life, if retarget { 18 } else { 20 });
        assert_eq!(trial.state.players[1].life, if retarget { 18 } else { 16 });
    }
}

#[test]
fn untargeted_copy_draws_for_the_live_spell_controller() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &COPY)]);
    let mut g = scenario(P);
    let draw = put(&mut g, P, "Divination", Hand);
    let copy = put(&mut g, Q, "Opt", Hand);
    cast(&mut g, draw, None);
    act(&mut g, Action::Pass);
    cast(&mut g, copy, Some(Target::Spell(draw)));
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 4);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
}

#[test]
fn exchanging_the_original_spell_in_response_changes_the_retargeting_player() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &COPY)]);
    let mut g = scenario(P);
    let original = put(&mut g, P, "Shock", Hand);
    let copy = put(&mut g, P, "Opt", Hand);
    cast(&mut g, original, Some(Target::Player(Q)));
    cast(&mut g, copy, Some(Target::Spell(original)));
    g.change_controller(g.object_ref(original), Q);
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(Q));
    branch(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(P),
        },
    );
    branch(&mut g, Action::FinishStackTargets);
    assert_eq!(g.state.stack.len(), 2);
    assert!(g.state.stack.iter().all(|spell| spell.controller == Q));
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 18);
    assert_eq!(g.state.players[1].life, 18);
    assert_eq!(g.state.players[0].spells_cast_this_turn, 2);
    assert_eq!(g.state.players[1].spells_cast_this_turn, 0);
}

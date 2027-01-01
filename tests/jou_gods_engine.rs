//! Draw evidence, ownership on departure and searches during resolution.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const FIRST_DRAW: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::RevealFirstOwnTurnDraw {
            land: 0,
            nonland: 1,
        }],
    }],
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::RevealedFirstDraw, &[Instruction::draw(1)]),
        TriggeredAbility {
            condition: TriggerCondition::RevealedFirstDraw,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(3)],
        },
    ],
    ..CardRules::EMPTY
};

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[track_caller]
fn branch(g: &mut Game, action: Action) {
    let actor = g.actor().unwrap();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let saved = g.snapshot();
    let mut indexed = g.clone();
    indexed.apply_index(actor, g.revision(), index).unwrap();
    act(g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);
}

#[test]
fn first_actual_draw_is_public_after_replacement_and_resumes_before_the_land_trigger() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &FIRST_DRAW)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let draw = put(&mut g, p, "Quick Study", Zone::Hand);
        let extra = put(&mut g, p, "Bear Cub", Zone::Library);
        let first = put(&mut g, p, "Island", Zone::Library);
        let replaced = put(&mut g, p, "Swamp", Zone::Library);
        g.replace_next_draw_with_top_exile_play(p, g.object_ref(source));
        cast(&mut g, draw, None);
        pass_pair(&mut g);
        assert_eq!(g.object_view(replaced).zone, Zone::Exile);
        assert_eq!(g.object_view(first).zone, Zone::Hand);
        assert_eq!(g.object_view(extra).zone, Zone::Library);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
        assert_eq!(g.state.stack.len(), 1);
        assert!(
            g.observe(p.other())
                .known_hand
                .contains(&g.object_ref(first))
        );
        assert!(g.observe(p).first_draw_reveal.is_none());
        g.move_object(source, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(g.object_view(extra).zone, Zone::Hand);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
        assert!(
            !g.observe(p.other())
                .known_hand
                .contains(&g.object_ref(extra))
        );
    }
}

#[test]
fn nonland_reveal_is_independent_of_optional_reveals_and_waits_for_the_complete_draw() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &FIRST_DRAW)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    put(&mut g, p, "God-Eternal Kefnet", Zone::Battlefield);
    let draw = put(&mut g, p, "Quick Study", Zone::Hand);
    let second = put(&mut g, p, "Mountain", Zone::Library);
    let first = put(&mut g, p, "Bear Cub", Zone::Library);
    cast(&mut g, draw, None);
    pass_pair(&mut g);
    assert!(
        g.observe(p.other())
            .known_hand
            .contains(&g.object_ref(first))
    );
    assert!(g.observe(p.other()).first_draw_reveal.is_none());
    assert!(g.observe(p).first_draw_reveal.is_some());
    assert_eq!(g.object_view(second).zone, Zone::Library);
    branch(&mut g, Action::DeclineDrawnCardReveal);
    assert_eq!(g.object_view(second).zone, Zone::Hand);
    assert!(
        !g.observe(p.other())
            .known_hand
            .contains(&g.object_ref(second))
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    branch(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    g.move_object(source, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 17);
}

#[test]
fn first_draw_on_an_opponents_turn_and_later_draws_after_entry_stay_private() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &FIRST_DRAW)]);
    let p = Player::P1;
    for own_turn in [true, false] {
        let mut g = scenario(if own_turn { p } else { p.other() });
        if own_turn {
            assert!(g.draw_one_unreplaced(p));
        }
        put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let draw = put(&mut g, p, "Quick Study", Zone::Hand);
        let first = put(&mut g, p, "Swamp", Zone::Library);
        if !own_turn {
            act(&mut g, Action::Pass);
        }
        cast(&mut g, draw, None);
        pass_pair(&mut g);
        assert_eq!(g.object_view(first).zone, Zone::Hand);
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            if own_turn { 3 } else { 2 }
        );
        assert!(
            !g.observe(p.other())
                .known_hand
                .contains(&g.object_ref(first))
        );
        assert!(g.state.stack.is_empty());
    }
}

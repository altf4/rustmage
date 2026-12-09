//! Read the effective mana value before a permanent is transferred or destroyed.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const fn target(kinds: u8, relation: i8) -> TargetPlan {
    TargetPlan::Single(TargetSpec::one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds,
        relation,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }))
}
const GIVE: CardRules = CardRules {
    effect: Effect::Spell(
        target(1 | 16, 0),
        &[
            Instruction::DrawScaled(
                PlayerSet::Controller,
                AmountValue::TargetPermanentManaValue(0),
            ),
            Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Opponent,
            },
        ],
    ),
    ..CardRules::EMPTY
};
const DESTROY: CardRules = CardRules {
    effect: Effect::Spell(
        target(16, -1),
        &[
            Instruction::IfTargetManaValueAtMost {
                maximum: 1,
                skip: 3,
            },
            Instruction::Destroy,
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::Skip(1),
            Instruction::Destroy,
        ],
    ),
    ..CardRules::EMPTY
};
const INDESTRUCTIBLE: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::INDESTRUCTIBLE,
    ..CardRules::EMPTY
};

#[test]
fn the_draw_uses_the_legal_permanent_and_only_that_object_changes_control() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &GIVE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    cast(&mut g, spell, Some(Target::Card(giant)));
    let mut stale = g.clone();
    stale.move_object(giant, Zone::Exile);
    stale.move_object(giant, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.state.players[p.index()].cards_drawn_this_turn, 0);
    assert_eq!(stale.object_view(giant).controller, p);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 4);
    assert_eq!(g.object_view(giant).controller, p.other());
    g.finish_cleanup();
    assert_eq!(g.object_view(giant).controller, p.other());
}
#[test]
fn a_small_artifact_earns_the_draw_after_the_destruction_attempt_even_if_indestructible() {
    let p = Player::P0;
    let lantern = Card::from_name("Soul-Guide Lantern").unwrap();
    for protected in [false, true] {
        let rules = if protected {
            vec![(Card::Divination, &DESTROY), (lantern, &INDESTRUCTIBLE)]
        } else {
            vec![(Card::Divination, &DESTROY)]
        };
        let _scope = fixture_rules::activate(&rules);
        for (name, small) in [("Soul-Guide Lantern", true), ("Goldvein Pick", false)] {
            let mut g = scenario(p);
            let spell = put(&mut g, p, "Divination", Zone::Hand);
            let artifact = put(&mut g, p.other(), name, Zone::Battlefield);
            cast(&mut g, spell, Some(Target::Card(artifact)));
            settle(&mut g);
            assert_eq!(
                g.state.players[p.index()].cards_drawn_this_turn,
                u64::from(small)
            );
            assert_eq!(
                g.object_view(artifact).zone,
                if small && protected {
                    Zone::Battlefield
                } else {
                    Zone::Graveyard
                }
            );
        }
    }
}

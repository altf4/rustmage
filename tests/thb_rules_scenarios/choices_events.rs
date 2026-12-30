//! Card types are sampled for the actual discard. Graveyard observers count batches.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Discard {
                players: PlayerSet::Opponent,
                amount: DiscardAmount::Cards(AmountValue::Fixed(1)),
                remember: Some(DiscardResult::Kinds),
            },
            Instruction::UnlessDiscardedNonland { skip: 1 },
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(3)),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn no_card_or_a_multitype_land_both_fail_the_nonland_discard_test() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &DISCARD)]);
    for (choice, life) in [
        (None, 17),
        (Some("Forest"), 17),
        (Some("Scene of the Crime"), 17),
        (Some("Shock"), 20),
    ] {
        let p = Player::P0;
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Divination", Zone::Hand);
        let discard = choice.map(|name| put(&mut g, p.other(), name, Zone::Hand));
        cast(&mut g, spell, None);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        if let Some(card) = discard {
            if matches!(g.state.pending, Pending::EffectDiscard { .. }) {
                branch(&mut g, Action::Discard { card });
            }
            assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        }
        settle(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, life, "{choice:?}");
    }
}
const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardsEnterYourGraveyardFromLibrary,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};
const MILL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Each, 3),
            Instruction::mill(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
#[test]
fn each_batch_of_nonlands_from_ones_own_library_triggers_once() {
    let _rules =
        fixture_rules::activate(&[(Card::Divination, &MILL), (Card::HillGiant, &OBSERVER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    for owner in [p, p.other()] {
        put(&mut g, owner, "Hill Giant", Zone::Battlefield);
        for _ in 0..4 {
            put(&mut g, owner, "Shock", Zone::Library);
        }
    }
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    for _ in 0..4 {
        if matches!(g.state.pending, Pending::Priority) {
            break;
        }
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    assert_eq!(g.state.players[p.other().index()].life, 21);
}

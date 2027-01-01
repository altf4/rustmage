//! Quantity-based activated costs, including X = 0.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const SHRINK: Instruction = Instruction::Grow {
    subject: Subject::Targets,
    amount: AmountValue::ChosenX,
    power: -1,
    toughness: -1,
};
const EXILE_X: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileXGraveyardCards,
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::mana_and_tap(ManaCost::ZERO)
        },
        one(TargetRule::CREATURE),
        &[Instruction::ActivationX, SHRINK],
    )],
    ..CardRules::EMPTY
};
const COUNTERS_X: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::RemoveChosenXPermanentCounters {
                    amount: None,
                    kind: CounterKind::PlusOne,
                    bearer_kinds: CREATURE_KIND,
                },
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana(ManaCost::BLACK)
        },
        one(TargetRule::CREATURE),
        &[SHRINK],
    )],
    ..CardRules::EMPTY
};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

#[test]
fn activated_exile_x_needs_both_mana_and_graveyard_cards() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EXILE_X)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let first = put(&mut g, p, "Island", Zone::Graveyard);
    let second = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Forest", Zone::Graveyard);
    for (mana, maximum) in [(1, 1), (4, 2)] {
        let mut branch = g.clone();
        branch.state.players[p.index()].mana = [0, 0, 0, 0, 0, mana];
        act(&mut branch, activate(source, 0));
        assert_eq!(
            branch.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 0,
                maximum
            }]
        );
        reject(&mut branch, Action::ChooseX { value: maximum + 1 });
        assert!(branch.x_choice().unwrap().contains(0));
    }
    assert!(
        [first, second, foreign]
            .iter()
            .all(|&id| g.object_view(id).zone == Zone::Graveyard)
    );
}

#[test]
fn activated_counter_x_counts_units_on_controlled_creatures_only() {
    let card = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(card, &COUNTERS_X)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, card, Zone::Battlefield);
    let ours = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.add_counter(ours, CounterKind::PlusOne, 50);
    g.add_counter(ours, CounterKind::Loyalty, 5);
    g.add_counter(enemy, CounterKind::PlusOne, 7);
    g.add_counter(source, CounterKind::PlusOne, 3);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
    act(&mut g, activate(source, 0));
    assert_eq!(
        g.x_choice().unwrap().intervals,
        [XInterval {
            minimum: 0,
            maximum: 50
        }]
    );
    check_numeric_proposal(&g, Action::ChooseX { value: 50 }, true);
    reject(&mut g, Action::ChooseX { value: 51 });
}

use rustmage_core::cards::{
    authored::{CardRules, one},
    *,
};

const PAY: Instruction = Instruction::MayPayCosts {
    payer: PlayerSet::Targeted,
    costs: &[
        ResolutionCost {
            objects: Some(ResolutionObjectCost {
                cost: AdditionalCost::DISCARD,
                count: 2,
            }),
            ..ResolutionCost::FREE
        },
        ResolutionCost {
            objects: Some(ResolutionObjectCost {
                cost: AdditionalCost::sacrifice(SacrificeFilter {
                    kinds: CREATURE_KIND | PLANESWALKER_KIND,
                    ..SacrificeFilter::ANY
                }),
                count: 1,
            }),
            ..ResolutionCost::FREE
        },
    ],
    skip: 1,
};
const LOSS: Instruction = Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(5));
pub(super) const TWICE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            PAY,
            Instruction::Skip(1),
            LOSS,
            PAY,
            Instruction::Skip(1),
            LOSS,
        ],
    ),
    ..CardRules::EMPTY
};

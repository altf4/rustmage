const PAYMENT: Instruction = Instruction::MayPayCosts {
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

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            PAYMENT,
            Instruction::Skip(1),
            LOSS,
            PAYMENT,
            Instruction::Skip(1),
            LOSS,
        ],
    ),
    ..CardRules::EMPTY
};

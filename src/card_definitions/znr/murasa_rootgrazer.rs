const TAP: ActivationCost = ActivationCost::TAP;
const CONTROLLED_BASIC: TargetRule = TargetRule::Filtered {
    base: &TargetRule::your_permanent(LAND_KIND),
    predicate: &TargetPredicate::Basic,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::VIGILANCE,
    activated: &[
        ActivatedAbility::untargeted(
            TAP,
            &[Instruction::DeployFilteredHandPermanents {
                maximum: 1,
                filter: SearchFilter::BasicLand,
            }],
        ),
        ActivatedAbility::battlefield(TAP, one(CONTROLLED_BASIC), &[Instruction::RETURN_TO_HAND]),
    ],
    ..CardRules::EMPTY
};

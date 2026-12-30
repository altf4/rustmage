pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ReturnPermanentsWithoutKindsCountControlledNontokens(LAND_KIND),
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 4,
                skip: 1,
            },
            Instruction::DeployFilteredHandPermanents {
                maximum: 1,
                filter: SearchFilter::Any,
            },
        ],
    ),
    ..CardRules::EMPTY
};

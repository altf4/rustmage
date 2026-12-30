pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::AdditionalLandPlays(AmountValue::Fixed(1)),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};

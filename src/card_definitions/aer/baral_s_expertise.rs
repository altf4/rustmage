pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(3, TargetRule::ARTIFACT_OR_CREATURE),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::CastHandFreeUpTo(AmountValue::Fixed(4)),
        ],
    ),
    ..CardRules::EMPTY
};

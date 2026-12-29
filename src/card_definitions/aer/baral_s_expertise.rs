pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(3, object(1 | 16)),
        &[
            Instruction::ReturnToHand,
            Instruction::CastHandFreeUpTo(AmountValue::Fixed(4)),
        ],
    ),
    ..CardRules::EMPTY
};

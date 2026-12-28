pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card(5487), 3),
            Instruction::CastHandFreeUpTo(AmountValue::Fixed(3)),
        ],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Destroy,
            Instruction::Proliferate(AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};

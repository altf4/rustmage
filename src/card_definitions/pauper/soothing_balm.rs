pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::GainLife(
            PlayerSet::Targeted,
            AmountValue::Fixed(5),
        )],
    ),
    ..CardRules::EMPTY
};

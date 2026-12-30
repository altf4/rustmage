pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::discard_from(
            PlayerSet::Targeted,
            AmountValue::ColorsSpent,
        )],
    ),
    ..CardRules::EMPTY
};

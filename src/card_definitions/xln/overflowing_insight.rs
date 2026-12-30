pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::Draw(
            PlayerSet::Targeted,
            AmountValue::Fixed(7),
        )],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Discard(
            PlayerSet::Opponent,
            AmountValue::Fixed(2),
        )],
    ),
    ..CardRules::EMPTY
};

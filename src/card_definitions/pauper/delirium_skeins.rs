pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::discard_from(
            PlayerSet::Each,
            AmountValue::Fixed(3),
        )],
    ),
    ..CardRules::EMPTY
};

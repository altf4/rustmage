pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Discard(PlayerSet::Each, AmountValue::Fixed(3))],
    ),
    ..CardRules::EMPTY
};

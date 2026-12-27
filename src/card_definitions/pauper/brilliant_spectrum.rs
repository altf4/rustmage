pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DrawScaled(PlayerSet::Controller, AmountValue::ColorsSpent),
            Instruction::Discard(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};

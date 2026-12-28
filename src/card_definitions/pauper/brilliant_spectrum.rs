pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, AmountValue::ColorsSpent),
            Instruction::discard(2),
        ],
    ),
    ..CardRules::EMPTY
};

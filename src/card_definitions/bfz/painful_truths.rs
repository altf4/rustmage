pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, AmountValue::ColorsSpent),
            Instruction::LoseLife(PlayerSet::Controller, AmountValue::ColorsSpent),
        ],
    ),
    ..CardRules::EMPTY
};

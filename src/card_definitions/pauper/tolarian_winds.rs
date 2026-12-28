pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DiscardHandRememberCount(PlayerSet::Controller),
            Instruction::Draw(PlayerSet::Controller, AmountValue::RememberedCount),
        ],
    ),
    ..CardRules::EMPTY
};

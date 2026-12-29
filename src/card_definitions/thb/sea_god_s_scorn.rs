pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(3, object(1 | 32)),
        &[Instruction::RETURN_TO_HAND],
    ),
    ..CardRules::EMPTY
};

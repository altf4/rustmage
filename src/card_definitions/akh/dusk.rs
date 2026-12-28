pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DestroyCreaturesWithPowerAtLeast(3)],
    ),
    ..CardRules::EMPTY
};

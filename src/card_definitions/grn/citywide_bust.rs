pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DestroyCreaturesWithToughnessAtLeast(4)],
    ),

    ..CardRules::EMPTY
};

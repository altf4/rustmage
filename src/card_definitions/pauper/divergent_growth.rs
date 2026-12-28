pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrantControlledLandManaUntilCleanup { colors: 31 }],
    ),
    ..CardRules::EMPTY
};

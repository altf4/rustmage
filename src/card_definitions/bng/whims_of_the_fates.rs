pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SeparatePermanentsIntoThreePilesAndSacrificeAtRandom],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::sacrifice_multicolored(PlayerSet::Each, 1)],
    ),
    ..CardRules::EMPTY
};

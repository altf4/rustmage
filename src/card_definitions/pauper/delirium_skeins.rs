pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Discard(PlayerSet::Each, 3)],
    ),
    ..CardRules::EMPTY
};

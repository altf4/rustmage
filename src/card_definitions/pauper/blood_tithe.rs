pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::drain_life(3)]),
    ..CardRules::EMPTY
};

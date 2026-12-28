pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::Surveil(5)]),
    ..CardRules::EMPTY
};

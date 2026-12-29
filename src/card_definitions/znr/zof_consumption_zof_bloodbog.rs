pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::lose_and_gain_life(4)]),
    ..CardRules::EMPTY
};

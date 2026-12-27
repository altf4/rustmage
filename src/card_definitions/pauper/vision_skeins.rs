pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::Draw(PlayerSet::Each, 2)]),
    ..CardRules::EMPTY
};

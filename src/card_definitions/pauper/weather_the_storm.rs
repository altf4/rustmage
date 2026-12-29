pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::gain_life(3)]),
    triggers: &[TriggeredAbility::STORM],
    ..CardRules::EMPTY
};

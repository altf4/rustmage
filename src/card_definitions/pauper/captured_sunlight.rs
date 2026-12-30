pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::gain_life(4)]),
    triggers: &[TriggeredAbility::CASCADE],
    ..CardRules::EMPTY
};

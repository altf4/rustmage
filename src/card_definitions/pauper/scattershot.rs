pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::damage(1)]),
    triggers: &[TriggeredAbility::STORM],
    ..CardRules::EMPTY
};

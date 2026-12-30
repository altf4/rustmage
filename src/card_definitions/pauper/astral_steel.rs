pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 1, 2)],
    ),
    triggers: &[TriggeredAbility::STORM],
    ..CardRules::EMPTY
};

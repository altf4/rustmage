pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::prevent_blocking(Subject::Targets)],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCast,
        &[Instruction::Cascade],
    )],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::prevent_blocking(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};

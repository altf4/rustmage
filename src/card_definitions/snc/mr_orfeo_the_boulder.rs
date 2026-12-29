pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YouAttack,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::double_power(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};

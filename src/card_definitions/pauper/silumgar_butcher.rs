pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::EXPLOIT,
        TriggeredAbility {
            condition: TriggerCondition::SelfExploits,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, -3, -3)],
        },
    ],
    ..CardRules::EMPTY
};

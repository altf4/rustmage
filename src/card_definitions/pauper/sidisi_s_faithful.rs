pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::Exploit]),
        TriggeredAbility {
            condition: TriggerCondition::SelfExploits,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ],
    ..CardRules::EMPTY
};

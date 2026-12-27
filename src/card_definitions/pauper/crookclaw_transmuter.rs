pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Creature),
        program: &[Instruction::SwitchPowerToughnessUntilEndOfTurn(
            Subject::Targets,
        )],
    }],
    ..CardRules::EMPTY
};

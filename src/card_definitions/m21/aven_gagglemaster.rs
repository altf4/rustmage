pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::Multiple {
                value: &AmountValue::ControlledCreatureKeywordCount(Keywords::FLYING),
                factor: 2,
            },
        )],
    }],
    ..CardRules::EMPTY
};

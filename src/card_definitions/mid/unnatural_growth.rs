pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EACH_BEGINNING_OF_COMBAT,
        targets: TargetPlan::NONE,
        program: &[Instruction::DoublePlayerCreatureStats(
            PlayerSet::Controller,
        )],
    }],
    ..CardRules::EMPTY
};

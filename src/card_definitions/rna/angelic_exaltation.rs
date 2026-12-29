pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureAttacksAlone,
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Entering,
            amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
            power: 1,
            toughness: 1,
        }],
    }],
    ..CardRules::EMPTY
};

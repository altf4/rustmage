// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureAttacksAlone,
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Entering,
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Kithkin"),
                ..CountFilter::controlled(0)
            })),
            power: 1,
            toughness: 1,
        }],
    }],
    ..CardRules::EMPTY
};

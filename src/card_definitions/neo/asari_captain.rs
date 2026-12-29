pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttacksAlone(&["Samurai", "Warrior"]),
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Entering,
            amount: AmountValue::Stat(StatValue::CountUnion(&[
                CountFilter {
                    subtype: Some("Samurai"),
                    ..CountFilter::controlled(0)
                },
                CountFilter {
                    subtype: Some("Warrior"),
                    ..CountFilter::controlled(0)
                },
            ])),
            power: 1,
            toughness: 0,
        }],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttacksAlone(&["Samurai", "Warrior"]),
        targets: TargetPlan::NONE,
        program: &[Instruction::GrowScaled {
            subject: Subject::Entering,
            amount: AmountValue::Stat(StatValue::CountUnion(&[
                CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Samurai"),
                    basic: false,
                    other: false,
                    cards_only: false,
                },
                CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Warrior"),
                    basic: false,
                    other: false,
                    cards_only: false,
                },
            ])),
            power: 1,
            toughness: 0,
        }],
    }],
    ..CardRules::EMPTY
};

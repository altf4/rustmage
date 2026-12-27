pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureAttacksAlone,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrowResolved {
            subject: Subject::Entering,
            value: ResolvedStatValue::Stat(StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 1,
                exclude: 0,
                basic: false,
                other: false,
                cards_only: false,
                subtype: None,
            })),
            power: 1,
            toughness: 1,
        }],
    }],
    ..CardRules::EMPTY
};

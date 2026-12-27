pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrowCreatures {
            filter: CreatureFilter {
                relation: 0,
                other: true,
                subtype: None,
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            },
            power: 1,
            toughness: 1,
        }],
    }],
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 5,
            cost: ManaCost {
                generic: 0,
                colored: [1, 0, 0, 0, 0, 0],
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

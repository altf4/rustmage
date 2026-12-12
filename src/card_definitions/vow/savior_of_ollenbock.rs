pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility::TRAINING,
        TriggeredAbility {
            condition: TriggerCondition::SelfTrains,
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Union(&[
                    TargetRule::Object {
                        zone: TargetZone::Battlefield,
                        kinds: 1,
                        relation: -1,
                        other: true,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    TargetRule::Object {
                        zone: TargetZone::Graveyard,
                        kinds: 1,
                        relation: -1,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                ]),
                min: 0,
                max: 1,
            }),
            program: &[Instruction::ExileAllTargetsLinkedToSource],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnLinkedExileToBattlefield],
        },
    ],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 3,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::Exile],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::IncreaseOpposingNoncreatureSpellCostUntilNextTurn(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1 | 64,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[
                Instruction::CaptureEntryResult,
                Instruction::ReturnTargets(ReturnSpec::OWNER),
                Instruction::ChooseCounterKindForEntryResult(&[
                    CounterKind::PlusOne,
                    CounterKind::Loyalty,
                ]),
            ],
        },
    ],
    ..CardRules::EMPTY
};

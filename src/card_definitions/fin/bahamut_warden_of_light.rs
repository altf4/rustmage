const WINGS: &[Instruction] = &[
    Instruction::affect_group(
        BattlefieldGroup::YOUR_OTHER_CREATURES,
        BattlefieldGroupEffect::AddCounters {
            kind: CounterKind::PlusOne,
            amount: AmountValue::Fixed(1),
            remember: true,
        },
    ),
    Instruction::GrantRememberedCreatures(Keywords::FLYING),
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: WINGS,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: WINGS,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::PERMANENT),
            program: &[
                Instruction::DESTROY,
                Instruction::ExileBattlefieldSourceReturn {
                    transformed: false,
                    under_owner: false,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};

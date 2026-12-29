const MESMERIZE: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::Chapter { number: 1 },
    targets: one(TargetRule::CREATURE),
    program: &[Instruction::GrantKeywords {
        subject: Subject::Targets,
        keywords: Keywords::CANT_BE_BLOCKED,
    }],
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[
        MESMERIZE,
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            ..MESMERIZE
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter {
                        kinds: 2,
                        ..BattlefieldFilter::OPPONENTS
                    }]),
                    BattlefieldGroupEffect::Tap,
                ),
                Instruction::ExileBattlefieldSourceReturn {
                    transformed: false,
                    under_owner: false,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};

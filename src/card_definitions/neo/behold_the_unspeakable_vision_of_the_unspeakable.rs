pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::CreatureStatsUntilNextTurn {
                filter: CreatureFilter::OPPONENTS,
                power: -2,
                toughness: 0,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[
                Instruction::IfResolvedStatAtLeast {
                    value: ResolvedStatValue::Stat(StatValue::ControllerHandSize),
                    minimum: 2,
                    skip: 3,
                },
                Instruction::scry(2),
                Instruction::draw(2),
                Instruction::Skip(1),
                Instruction::draw(4),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: false,
            }],
        ),
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 2,
            toughness: 10,
        }),
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::ScheduleEndCombatWithTargets {
            ability: 1,
            include_source: true,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: false,
            }],
        ),
    ],
    activated: &[ActivatedAbility::crew::<4>()],
    ..CardRules::EMPTY
};

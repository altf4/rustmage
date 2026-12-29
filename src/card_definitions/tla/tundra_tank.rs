pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::AddCombatRed(AmountValue::Fixed(1))]),
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::INDESTRUCTIBLE,
            }],
        },
    ],
    activated: &[ActivatedAbility::crew::<1>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 4,
            toughness: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

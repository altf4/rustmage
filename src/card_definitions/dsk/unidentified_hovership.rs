pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(
                1,
                TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::ToughnessAtMost(5),
                },
            ),
            program: &[Instruction::EXILE_LINKED],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::SelfLeaves,
            &[Instruction::ManifestDreadForLinkedExileOwners],
        ),
    ],
    activated: &[ActivatedAbility::crew::<1>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 2,
            toughness: 2,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

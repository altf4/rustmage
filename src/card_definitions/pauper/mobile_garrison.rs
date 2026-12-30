pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            other: true,
            ..ObjectTarget::YOURS
        })),
        program: &[Instruction::Untap(Subject::Targets)],
    }],
    activated: &[ActivatedAbility::crew::<2>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 3,
            toughness: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Union(&[
            TargetRule::CREATURE,
            TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Vehicle"),
            },
        ])),
        program: &[Instruction::grow(Subject::Targets, 2, 0)],
    }],
    activated: &[ActivatedAbility::crew::<1>()],
    keywords: Keywords::FLASH,
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 3,
            toughness: 1,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

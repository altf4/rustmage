pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 6,
            toughness: 6,
        }),
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
            one(TargetRule::Filtered {
                base: &TargetRule::Object(ObjectTarget {
                    other: true,
                    ..ObjectTarget::YOURS
                }),
                predicate: &TargetPredicate::Subtype("Vehicle"),
            }),
            &[Instruction::animate(
                Subject::Targets,
                &AnimationSpec::artifact(AnimationDuration::EndOfTurn),
            )],
        ),
        ActivatedAbility::untargeted(ActivationCost::ZERO, &[Instruction::Crew { minimum: 4 }]),
    ],
    ..CardRules::EMPTY
};

const ACTIVATE: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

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
        ActivatedAbility {
            cost: ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Object(ObjectTarget {
                    other: true,
                    ..ObjectTarget::YOURS
                }),
                predicate: &TargetPredicate::Subtype("Vehicle"),
            }),
            program: &[Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: None,
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
            )],
            ..ACTIVATE
        },
        ActivatedAbility {
            program: &[Instruction::Crew { minimum: 4 }],
            ..ACTIVATE
        },
    ],
    ..CardRules::EMPTY
};

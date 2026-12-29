pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::VIGILANCE,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((Some(CounterKind::Oil), 1)),
                ..ActivationCost::ZERO
            },
            &[Instruction::AnimateSubject {
                subject: Subject::Source,
                spec: AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: None,
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
            }],
        ),
        ActivatedAbility::crew::<3>(),
    ],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 1)],
        vehicle_stats: Some(Stats {
            power: 5,
            toughness: 5,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

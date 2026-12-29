// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(1)])],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(3),
                    filter: SacrificeFilter::OTHER_CREATURE,
                }),
                ..ActivationCost::ZERO
            },
            &[
                Instruction::animate(
                    Subject::Source,
                    &AnimationSpec {
                        artifact: true,
                        creature_types: AnimationCreatureTypes::Unchanged,
                        base: None,
                        keywords: Keywords::FLYING,
                        duration: AnimationDuration::EndOfTurn,
                    },
                ),
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            ],
        ),
        ActivatedAbility::crew::<1>(),
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 2,
            toughness: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

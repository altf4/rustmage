// Exhaust animation is permanent; the independent Crew animation lasts until cleanup.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::attacks(&[Instruction::create_tokens(
        Card(5302),
        1,
    )])],
    activated: &[
        ActivatedAbility {
            exhaust: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(generic(3)),
                &[
                    Instruction::animate(
                        Subject::Source,
                        &AnimationSpec {
                            artifact: true,
                            creature_types: AnimationCreatureTypes::Unchanged,
                            base: None,
                            keywords: Keywords::NONE,
                            duration: AnimationDuration::Permanent,
                        },
                    ),
                    Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                ],
            )
        },
        ActivatedAbility::crew::<1>(),
    ],
    extras: &CardExtras {
        exhaust_mask: 1,
        vehicle_stats: Some(Stats {
            power: 3,
            toughness: 2,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

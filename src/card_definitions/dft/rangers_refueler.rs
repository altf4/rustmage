// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ExhaustAbilityActivated,
        &[Instruction::draw(1)],
    )],
    activated: &[
        ActivatedAbility {
            exhaust: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(generic(4)),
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
        ActivatedAbility::crew::<2>(),
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 3,
            toughness: 3,
        }),
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

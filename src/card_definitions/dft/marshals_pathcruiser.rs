// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::search(
        SearchSpec::reveal_to_hand(SearchFilter::BasicLand, 1),
    )])],
    activated: &[
        ActivatedAbility {
            exhaust: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(0, &ChoiceColor::ALL)),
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
                    Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
                ],
            )
        },
        ActivatedAbility::crew::<5>(),
    ],
    extras: &CardExtras {
        exhaust_mask: 1,
        vehicle_stats: Some(Stats {
            power: 6,
            toughness: 5,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

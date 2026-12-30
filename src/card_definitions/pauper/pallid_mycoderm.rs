pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),

    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Spore,
            1,
        )],
    )],

    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((Some(CounterKind::Spore), 3)),
                ..ActivationCost::ZERO
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(6979), 1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    subtype: Some("Saproling"),
                    ..SacrificeFilter::ANY
                })),
                ..ActivationCost::ZERO
            },
            &[Instruction::grow_group(
                BattlefieldGroup::Matching(&[
                    BattlefieldFilter {
                        subtype: Some("Fungus"),
                        ..BattlefieldFilter::YOUR_CREATURE
                    },
                    BattlefieldFilter {
                        subtype: Some("Saproling"),
                        ..BattlefieldFilter::YOUR_CREATURE
                    },
                ]),
                1,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};

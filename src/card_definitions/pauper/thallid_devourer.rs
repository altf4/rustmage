pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),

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
            &[Instruction::grow(Subject::Source, 1, 2)],
        ),
    ],
    ..CardRules::EMPTY
};

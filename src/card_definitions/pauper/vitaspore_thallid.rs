pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),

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
        ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    subtype: Some("Saproling"),
                    ..SacrificeFilter::ANY
                })),
                ..ActivationCost::ZERO
            },
            one(TargetRule::CREATURE),
            &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            }],
        ),
    ],
    ..CardRules::EMPTY
};

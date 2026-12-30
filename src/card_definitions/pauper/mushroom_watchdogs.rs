pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::FOOD)),
                ..ActivationCost::ZERO
            },
            &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::VIGILANCE,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};

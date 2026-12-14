pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Search(SearchSpec {
                filter: SearchFilter::AnyOf(&[
                    SearchFilter::AllOf(&[
                        SearchFilter::Snow,
                        SearchFilter::Kinds(1 | 2 | 16 | 32 | 64 | 256),
                    ]),
                    SearchFilter::Legendary,
                    SearchFilter::Subtype("Saga"),
                ]),
                maximum: 1,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: true,
            }),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::SnowManaSpent),
        ],
    ),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

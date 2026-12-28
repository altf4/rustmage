pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::AnyOf(&[
                    SearchFilter::AllOf(&[
                        SearchFilter::Snow,
                        SearchFilter::Kinds(1 | 2 | 16 | 32 | 64 | 256),
                    ]),
                    SearchFilter::Legendary,
                    SearchFilter::Subtype("Saga"),
                ]),
                1,
            )),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::SnowManaSpent),
        ],
    ),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

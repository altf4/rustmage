pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SacrificeAndCount {
                filter: SacrificeFilter {
                    kinds: 2,
                    keywords: Keywords::NONE,
                    other: false,
                    source_only: false,
                    nonland: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: AmountValue::ChosenX,
            },
            Instruction::DrawScaled(PlayerSet::Controller, AmountValue::MovedCount),
            Instruction::AdditionalLandPlaysScaled(AmountValue::ChosenX),
            Instruction::ControlledLandsEnterTappedUntilCleanup,
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SacrificeAndCount {
                filter: SacrificeFilter::LAND,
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

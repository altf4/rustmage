pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeAndCount,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::LAND,
                amount: AmountValue::ChosenX,
                optional_skip: None,
            },
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
            Instruction::AdditionalLandPlays(AmountValue::ChosenX),
            Instruction::ControlledLandsEnterTappedUntilCleanup,
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

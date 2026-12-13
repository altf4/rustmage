pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnGraveyardToHandAsCost(SearchFilter::AnyOf(&[
                    SearchFilter::Subtype("Elf"),
                    SearchFilter::Land,
                ])),
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 0,
                    subtype: None,
                    keywords: Keywords::NONE,
                    source_only: false,
                    other: false,
                    nonland: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCountShortfall(1),
                minimum: 1,
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};

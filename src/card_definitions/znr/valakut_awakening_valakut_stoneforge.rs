pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::BottomHandRememberCount,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 0,
                    keywords: Keywords::NONE,
                    other: false,
                    source_only: false,
                    nonland: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 0,
                optional_skip: None,
            },
            Instruction::DrawScaled(
                PlayerSet::Controller,
                AmountValue::Sum(&[AmountValue::MovedCount, AmountValue::Fixed(1)]),
            ),
        ],
    ),
    ..CardRules::EMPTY
};

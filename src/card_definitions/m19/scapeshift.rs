pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::MaySacrificeAnyNumber(SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 2,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            }),
            Instruction::SearchScaled {
                spec: SearchSpec::to_battlefield(SearchFilter::Land, 0, true),
                maximum: AmountValue::MovedCount,
            },
        ],
    ),
    ..CardRules::EMPTY
};

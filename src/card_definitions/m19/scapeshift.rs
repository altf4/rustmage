pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::MaySacrificeAnyNumber(SacrificeFilter::LAND),
            Instruction::SearchScaled {
                spec: SearchSpec::to_battlefield(SearchFilter::Land, 0, true),
                maximum: AmountValue::MovedCount,
            },
        ],
    ),
    ..CardRules::EMPTY
};

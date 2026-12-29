pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CaptureSearchResult,
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true)),
            Instruction::AnimateSearchResultWithCounters {
                spec: AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Fractal"]),
                    base: Some((0, 0)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::Permanent,
                },
                colors: colors::BLUE | colors::GREEN,
                counter: CounterKind::PlusOne,
                amount: AmountValue::Stat(StatValue::LandsEnteredThisTurn),
            },
        ],
    ),
    ..CardRules::EMPTY
};

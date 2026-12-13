pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CaptureSearchResult,
            Instruction::Search(SearchSpec {
                filter: SearchFilter::BasicLand,
                maximum: 1,
                destination: SearchDestination::Battlefield,
                tapped: true,
                reveal: false,
            }),
            Instruction::AnimateSearchResultWithCounters {
                spec: AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Fractal"]),
                    base: Some((0, 0)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::Permanent,
                },
                colors: (1 << 1) | (1 << 4),
                counter: CounterKind::PlusOne,
                amount: AmountValue::Stat(StatValue::LandsEnteredThisTurn),
            },
        ],
    ),
    ..CardRules::EMPTY
};

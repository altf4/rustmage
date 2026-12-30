pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SearchDifferentNamesWithoutShuffle(SearchSpec {
                filter: SearchFilter::ColorCount(ColorCount::Exactly(1)),
                maximum: 3,
                destination: SearchDestination::ExileAndRemember,
                tapped: false,
                reveal: false,
            }),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnRememberedExileToLibrary,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::ShuffleAfterSearches,
            Instruction::CastRememberedExilesFree,
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};

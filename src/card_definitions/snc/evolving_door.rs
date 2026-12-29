pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            &[
                Instruction::CaptureSearchResult,
                Instruction::SearchCreatureWithMoreColorsThanSacrificed(SearchSpec {
                    filter: SearchFilter::Creature,
                    maximum: 1,
                    destination: SearchDestination::Exile,
                    tapped: false,
                    reveal: false,
                }),
                Instruction::CastExiledSearchResultPaid,
            ],
        )
    }],
    ..CardRules::EMPTY
};

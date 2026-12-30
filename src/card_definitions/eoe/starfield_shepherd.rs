pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        warp: Some(&WarpSpec::fixed(ManaCost::with_symbols(
            1,
            &[ChoiceColor::White],
        ))),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::enters(&[Instruction::search(
        SearchSpec::reveal_to_hand(
            SearchFilter::AnyOf(&[
                SearchFilter::AllOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Plains")]),
                SearchFilter::KindsManaValue {
                    kinds: CREATURE_KIND,
                    minimum: 0,
                    maximum: 1,
                },
            ]),
            1,
        ),
    )])],
    ..CardRules::EMPTY
};

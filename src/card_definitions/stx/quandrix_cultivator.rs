pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::AllOf(&[
                SearchFilter::BasicLand,
                SearchFilter::AnyOf(&[
                    SearchFilter::Subtype("Forest"),
                    SearchFilter::Subtype("Island"),
                ]),
            ]),
            1,
            false,
        )),
    ])],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(
            1,
            &[ChoiceColor::Blue, ChoiceColor::Green, ChoiceColor::Green],
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

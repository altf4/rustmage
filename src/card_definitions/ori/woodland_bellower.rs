pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::AllOf(&[
                SearchFilter::Creature,
                SearchFilter::Nonlegendary,
                SearchFilter::ColorsAtMostManaValue {
                    colors: colors::GREEN,
                    maximum: 3,
                },
            ]),
            1,
            false,
        )),
    ])],
    ..CardRules::EMPTY
};

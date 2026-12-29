pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::MayPayMana {
            cost: ManaCost::with_symbols(1, &[ChoiceColor::Green]),
            skip: 1,
        },
        Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::Name("Llanowar Sentinel"),
            1,
            false,
        )),
    ])],
    ..CardRules::EMPTY
};

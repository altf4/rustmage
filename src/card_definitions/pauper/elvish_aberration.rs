pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    activated: &[
        ActivatedAbility::cycling_with(
            generic(2),
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Forest"),
                1,
            ))],
        ),
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Green,
            3,
        ))]),
    ],
    ..CardRules::EMPTY
};

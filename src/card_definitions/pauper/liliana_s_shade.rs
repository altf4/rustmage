pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Swamp"),
            1,
        )),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
        &[Instruction::grow(Subject::Source, 1, 1)],
    )],
    ..CardRules::EMPTY
};

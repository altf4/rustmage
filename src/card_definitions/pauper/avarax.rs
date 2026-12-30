pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::search(SearchSpec::reveal_to_hand(SearchFilter::Name("Avarax"), 1)),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    ..CardRules::EMPTY
};

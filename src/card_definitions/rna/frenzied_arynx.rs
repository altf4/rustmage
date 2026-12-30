pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::RIOT.union(Keywords::TRAMPLE),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            4,
            &[ChoiceColor::Red, ChoiceColor::Green],
        )),
        &[Instruction::grow(Subject::Source, 3, 0)],
    )],
    ..CardRules::EMPTY
};

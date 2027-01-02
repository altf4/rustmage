pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::REACH,
    activated: &[ActivatedAbility::scavenge(ManaCost::with_symbols(
        4,
        &[ChoiceColor::Green; 2],
    ))],
    ..CardRules::EMPTY
};

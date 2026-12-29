pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        ActivatedAbility::cycling(generic(2)),
        ActivatedAbility::unearth(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
    ],
    ..CardRules::EMPTY
};

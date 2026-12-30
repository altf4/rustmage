pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::investigate(Card(5296), 2)]),
        TriggeredAbility::EVOKE_SACRIFICE,
    ],
    extras: &CardExtras::evoke(&[ManaCost::with_symbols(
        0,
        &[ChoiceColor::Blue, ChoiceColor::Green],
    )]),
    ..CardRules::EMPTY
};

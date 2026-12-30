pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::draw(2)]),
        TriggeredAbility::EVOKE_SACRIFICE,
    ],
    extras: &CardExtras::evoke(&[ManaCost::with_symbols(2, &[ChoiceColor::Blue])]),
    ..CardRules::EMPTY
};

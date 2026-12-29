pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::enters(&[Instruction::scry(2)]),
    ],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};

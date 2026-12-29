pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility::enters(&[Instruction::surveil(2)]),
    ],
    ..CardRules::EMPTY
};

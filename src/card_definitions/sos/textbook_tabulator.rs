pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::surveil(2)]),
        TriggeredAbility::INCREMENT,
    ],
    ..CardRules::EMPTY
};

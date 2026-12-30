pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::DamageAttackedPlayerOrPlaneswalker(1),
    ])],
    ..CardRules::EMPTY
};

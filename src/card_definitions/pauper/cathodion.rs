pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::dies(&[Instruction::AddMana(
        ManaProduction::colorless(3),
    )])],
    ..CardRules::EMPTY
};

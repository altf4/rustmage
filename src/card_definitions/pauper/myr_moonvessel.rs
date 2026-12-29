pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::dies(&[Instruction::AddMana(
        ManaProduction::colorless(1),
    )])],
    ..CardRules::EMPTY
};

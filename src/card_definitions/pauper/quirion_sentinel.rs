pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::AddMana(
        ManaProduction::any_color(1),
    )])],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::AddMana(
        ManaProduction::colored(ChoiceColor::Red, 1),
    )])],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::add_mana(
        ManaUnit::Colored(ChoiceColor::Red),
        AmountValue::Stat(StatValue::PartySize),
    )])],
    ..CardRules::EMPTY
};

// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility::attacks(&[Instruction::add_turn_mana(
        ManaUnit::Colored(ChoiceColor::Red),
        AmountValue::Fixed(1),
    )])],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::add_turn_mana(
            ManaUnit::Colored(ChoiceColor::Green),
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};

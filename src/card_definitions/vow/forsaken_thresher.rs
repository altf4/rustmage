pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    deck_limit: None,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_FIRST_MAIN,
        &[Instruction::AddMana(ManaProduction::any_color(1))],
    )],
    ..CardRules::EMPTY
};

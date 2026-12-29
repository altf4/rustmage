pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::exile_for_play(
            AmountValue::Fixed(1),
            ExileWindow::WhileSourceControlled,
        )],
    )],
    ..CardRules::EMPTY
};

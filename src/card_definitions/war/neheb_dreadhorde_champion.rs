// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker,
        &[
            Instruction::DiscardAnyRememberCount(PlayerSet::Controller),
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
            Instruction::add_turn_mana(
                ManaUnit::Colored(ChoiceColor::Red),
                AmountValue::MovedCount,
            ),
        ],
    )],
    ..CardRules::EMPTY
};

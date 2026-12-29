pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::may(2),
            Instruction::DiscardHandRememberCount(PlayerSet::Controller),
            Instruction::Draw(PlayerSet::Controller, AmountValue::RememberedCount),
        ],
    )],
    ..CardRules::EMPTY
};

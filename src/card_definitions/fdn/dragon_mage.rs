pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::discard_hand(PlayerSet::Each),
            Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(7)),
        ],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};

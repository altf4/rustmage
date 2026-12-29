pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDamaged,
        &[Instruction::ExileTopChoosePlay {
            amount: AmountValue::DamageReceivedAmount,
            next_turn: true,
        }],
    )],
    keywords: Keywords::HASTE.union(Keywords::CANT_BLOCK),
    ..CardRules::EMPTY
};

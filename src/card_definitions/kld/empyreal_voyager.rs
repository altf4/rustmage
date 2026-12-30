pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::DamageEventAmount,
        }],
    )],
    ..CardRules::EMPTY
};

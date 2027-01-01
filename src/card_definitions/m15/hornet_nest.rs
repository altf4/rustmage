pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDamaged,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(19450),
            amount: AmountValue::DamageReceivedAmount,
            tapped: false,
        }],
    )],
    ..CardRules::EMPTY
};

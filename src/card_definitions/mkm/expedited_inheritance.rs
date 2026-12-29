pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreatureDamaged {
            relation: CastRelation::Any,
        },
        &[
            Instruction::may_for(PlayerSet::EventObjectController, 1),
            Instruction::ExileTopPlay {
                player: PlayerSet::EventObjectController,
                amount: AmountValue::DamageReceivedAmount,
                next_turn: true,
            },
        ],
    )],
    ..CardRules::EMPTY
};

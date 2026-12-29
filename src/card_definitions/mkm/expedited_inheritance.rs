pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDamaged {
            relation: CastRelation::Any,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_for(PlayerSet::EventObjectController, 1),
            Instruction::ExileTopPlay {
                player: PlayerSet::EventObjectController,
                amount: AmountValue::DamageReceivedAmount,
                next_turn: true,
            },
        ],
    }],
    ..CardRules::EMPTY
};

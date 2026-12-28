pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: false,
            opponent_only: true,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::DiscardRandomRememberCount(PlayerSet::DamagedPlayer, 1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::Draw(PlayerSet::DamagedPlayer, AmountValue::Fixed(1)),
        ],
    }],
    ..CardRules::EMPTY
};

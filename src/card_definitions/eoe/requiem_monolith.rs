pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfDamaged),
        &[
            Instruction::Draw(PlayerSet::Controller, AmountValue::DamageReceivedAmount),
            Instruction::LoseLife(PlayerSet::Controller, AmountValue::DamageReceivedAmount),
        ],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::CREATURE),
            &[
                Instruction::GrantUntilEndTurn { ability: 0 },
                Instruction::may_for(PlayerSet::TargetController, 1),
                Instruction::damage(1),
            ],
        )
    }],
    ..CardRules::EMPTY
};

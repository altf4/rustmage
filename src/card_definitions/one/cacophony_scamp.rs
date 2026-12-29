pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_sacrifice(SacrificeFilter::SOURCE, 1),
                Instruction::Proliferate(AmountValue::Fixed(1)),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage(AmountValue::DeathEventPower)],
        },
    ],
    ..CardRules::EMPTY
};

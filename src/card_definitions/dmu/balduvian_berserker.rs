pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::EnlistBonus,
            &[Instruction::ResolveEnlistBonus],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage_amount(AmountValue::DeathEventPower)],
        },
    ],
    ..CardRules::EMPTY
};

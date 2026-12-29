pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Eerie,
            &[Instruction::grow(Subject::Source, 2, 0)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage_amount(AmountValue::DeathEventPower)],
        },
    ],
    ..CardRules::EMPTY
};

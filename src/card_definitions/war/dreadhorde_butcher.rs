pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage_amount(AmountValue::DeathEventPower)],
        },
    ],
    ..CardRules::EMPTY
};

// Extort is untargeted. The paid attack rule changes assignment, never power.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    triggers: &[
        TriggeredAbility::EXTORT,
        TriggeredAbility::untargeted(
            TriggerCondition::YouAttack,
            &[
                Instruction::may_pay_life(2, 1),
                Instruction::CombatDamageByGreaterToughnessThisTurn,
            ],
        ),
    ],
    ..CardRules::EMPTY
};

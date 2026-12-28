pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesBlocked,
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseLife(
                PlayerSet::EventPlayer,
                AmountValue::Fixed(4),
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacksAndIsUnblocked,
            targets: TargetPlan::NONE,
            program: &[Instruction::CastFilteredHandFree(
                CastFilter::InstantSorcery,
            )],
        },
    ],
    ..CardRules::EMPTY
};

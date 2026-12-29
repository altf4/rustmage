pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility::OFFSPRING_COPY,
        TriggeredAbility {
            condition: TriggerCondition::LANDFALL,
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::damage(1)],
        },
    ],
    extras: &CardExtras {
        offspring_cost: Some(generic(2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

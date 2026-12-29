pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::CANT_BE_BLOCKED,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::draw(1),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::GRAVEYARD_CARDS,
                    minimum: None,
                    maximum: Some(6),
                },
                skip: 1,
            },
            Instruction::discard(1),
        ],
    }],
    ..CardRules::EMPTY
};

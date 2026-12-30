pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::discard(1), Instruction::draw(1)]),
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
                event: &TriggerCondition::SelfFirstAttack,
            },
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::Untap(Subject::Targets),
                Instruction::AdditionalCombat,
            ],
        },
    ],
    ..CardRules::EMPTY
};

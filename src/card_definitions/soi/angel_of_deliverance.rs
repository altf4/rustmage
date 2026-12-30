pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SourceDealtDamage,
            guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
        },
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::EXILE],
    }],
    ..CardRules::EMPTY
};

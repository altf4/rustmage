// Complete pinned front-face rules; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::EACH_END_STEP,
            guard: StepGuard::at_least(StatValue::CreaturesDiedThisTurn, 3),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PrepareSource],
    }],
    extras: &CardExtras {
        prepared_spell: Some(Card(5459)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

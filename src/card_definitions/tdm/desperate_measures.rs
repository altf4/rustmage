// The delayed ability follows this exact target's graveyard departure under your control.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 1, -1),
            Instruction::DelayTargetEvent {
                event: DelayedTargetEvent::GraveyardUnderControllerOnce,
                ability: 0,
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(2)],
    }],
    ..CardRules::EMPTY
};

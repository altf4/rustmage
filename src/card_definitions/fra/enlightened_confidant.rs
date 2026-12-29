// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::YOUR_END_STEP,
            guard: StepGuard::GainedLife,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ArrangeLibrary {
            player: PlayerSet::Controller,
            operation: LibraryArrangement::ReturnSurveilledByLifeGained,
            amount: AmountValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

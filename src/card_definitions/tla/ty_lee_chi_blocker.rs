// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLASH,
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[
                Instruction::Tap(Subject::Targets),
                Instruction::PreventTargetUntapWhileSourceControlled,
            ],
        },
    ],
    ..CardRules::EMPTY
};

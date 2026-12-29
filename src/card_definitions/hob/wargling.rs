// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::NONE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::at_least(
                StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                },
                1,
            ),
            event: &TriggerCondition::SelfAttacks,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grow(Subject::Source, 1, 0),
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::TRAMPLE),
        ],
    }],
    ..CardRules::EMPTY
};

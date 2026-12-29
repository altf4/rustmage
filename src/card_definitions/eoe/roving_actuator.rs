// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::VoidActive,
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::up_to(
            1,
            TargetRule::Object(ObjectTarget {
                kinds: 4 | 8,
                max_mana: 2,
                ..ObjectTarget::YOUR_GRAVEYARD
            }),
        ),
        program: &[Instruction::ExileTargetsCopyFreeWithBudget {
            mana_value: u64::MAX,
        }],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::NonlandEntriesThisTurn, 2),
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        },
        targets: TargetPlan::up_to(1, TargetRule::YOUR_CREATURE),
        program: &[Instruction::AttachSource],
    }],
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 0)],
    }],
    ..CardRules::EMPTY
};

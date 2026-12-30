pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::AttachSource],
        },
        TriggeredAbility {
            condition: TriggerCondition::EquippedAttacks,
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
        },
    ],
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
    }],
    ..CardRules::EMPTY
};

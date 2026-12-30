pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EquippedAttacks,
        targets: TargetPlan::up_to(1, TargetRule::CREATURE),
        program: &[
            Instruction::cannot_be_blocked(Subject::Targets),
            Instruction::SetBaseStats {
                subject: Subject::Targets,
                power: Some(1),
                toughness: Some(1),
            },
        ],
    }],
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 0)],
    }],
    ..CardRules::EMPTY
};

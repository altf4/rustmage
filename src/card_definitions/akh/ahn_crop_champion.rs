// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackExert { trigger: Some(0) }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackExerted,
        targets: TargetPlan::NONE,
        program: &[Instruction::UntapCreatures(CreatureFilter {
            relation: 0,
            other: true,
            subtype: None,
            keyword: Keywords::NONE,
            attacking: false,
            tokens: None,
            artifact: false,
        })],
    }],
    ..CardRules::EMPTY
};

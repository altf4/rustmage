// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::HASTE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackExert { trigger: Some(0) }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackExerted,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::prevent_blocking(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};

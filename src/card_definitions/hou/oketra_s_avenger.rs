pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackExert { trigger: Some(0) }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttackExerted,
        &[Instruction::PreventCombatDamageTo(Subject::Source)],
    )],
    ..CardRules::EMPTY
};

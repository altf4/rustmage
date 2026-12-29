pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackExert { trigger: Some(0) }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackExerted,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            max_mana: 2,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};

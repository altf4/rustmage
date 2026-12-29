// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackExertOncePerTurn { trigger: Some(0) }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackExerted,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::affect_group(
                BattlefieldGroup::YOUR_OTHER_CREATURES,
                BattlefieldGroupEffect::UNTAP,
            ),
            Instruction::AdditionalCombat,
        ],
    }],
    ..CardRules::EMPTY
};

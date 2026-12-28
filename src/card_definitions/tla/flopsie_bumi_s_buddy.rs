// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCreatureCounters {
            creatures: CreatureSet::YOURS,
            kind: CounterKind::PlusOne,
            amount: 1,
            remember: false,
        }],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledCreaturesWithPowerAtLeastMaxOneBlocker(4)],
    }],
    ..CardRules::EMPTY
};

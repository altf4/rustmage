// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::your_permanent(LAND_KIND)),
        program: &[
            Instruction::AnimateEarthbendTargets,
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::RegisterEarthbendReturn,
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::CounterKeywords(
            CounterGrant::plus_one(Keywords::TRAMPLE),
        )],
    }],
    ..CardRules::EMPTY
};

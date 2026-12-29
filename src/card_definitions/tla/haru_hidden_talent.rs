// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Ally"])),
        targets: one(TargetRule::your_permanent(LAND_KIND)),
        program: &[
            Instruction::AnimateEarthbendTargets,
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::RegisterEarthbendReturn,
        ],
    }],
    ..CardRules::EMPTY
};

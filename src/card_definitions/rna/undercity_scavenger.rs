// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MaySacrificeForManaValue {
                filter: SacrificeFilter::OTHER_CREATURE,
                skip: 2,
            },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
            Instruction::scry(2),
        ],
    }],
    ..CardRules::EMPTY
};

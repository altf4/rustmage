pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::draw(3),
            Instruction::DiscardRandomRememberSharedKinds(PlayerSet::Controller, 2),
            Instruction::IfDiscardedKinds {
                kinds: u16::MAX,
                skip: 1,
            },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
        ],
    }],
    ..CardRules::EMPTY
};

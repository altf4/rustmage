pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::draw(1),
        ],
    ),
    extras: &CardExtras {
        omen_parent: Some(Card(1494)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

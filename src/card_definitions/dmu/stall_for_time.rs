pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::IfKicked { skip: 1 },
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            Instruction::draw(1),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[Instruction::DoubleCounterKind {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
        }],
    ),
    extras: &CardExtras {
        additional_target_mana: Some(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

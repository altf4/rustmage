pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::Untap(Subject::Targets),
        ],
    ),
    extras: &CardExtras {
        additional_target_mana: Some(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

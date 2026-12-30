pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::Mill(PlayerSet::Opponent, MillAmount::HalfLibraryRoundedUp),
            Instruction::Skip(1),
            Instruction::mill(PlayerSet::Opponent, 8),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

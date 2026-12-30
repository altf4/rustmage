pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::opposing_permanent(
            CREATURE_KIND | PLANESWALKER_KIND,
        )),
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::PutTargetsInLibrary(LibraryPosition::Bottom),
            Instruction::Skip(1),
            Instruction::RETURN_TO_HAND,
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

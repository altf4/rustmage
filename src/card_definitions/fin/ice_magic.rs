pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Blizzard — {0} — Return target creature to its owner's hand.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Blizzara — {2} — Target creature's owner puts it on their choice of the top or bottom of their library.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::OwnerLibrary(OwnerLibraryChoice::TopOrBottom)],
        },
        SpellMode {
            text: "Blizzaga — {5}{U} — Target creature's owner shuffles it into their library.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::ShuffleTargetIntoLibrary],
        },
    ]),
    mode_costs: Some(&[
        ManaCost::ZERO,
        generic(2),
        ManaCost::with_symbols(5, &[ChoiceColor::Blue]),
    ]),
    ..CardRules::EMPTY
};

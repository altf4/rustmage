const OPPONENT: TargetPlan = one(TargetRule::Player {
    opponent_only: true,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        OPPONENT,
        &[
            Instruction::RevealTargetHandExileNonlandRemember,
            Instruction::IfRememberedExileMatches {
                filter: LibrarySelectionFilter::AnyOf(&[
                    LibrarySelectionFilter::Kinds(8),
                    LibrarySelectionFilter::Keyword(Keywords::FLASH),
                ]),
                skip: 2,
            },
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::Skip(1),
            Instruction::lose_life(1),
        ],
    ),
    ..CardRules::EMPTY
};

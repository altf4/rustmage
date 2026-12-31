pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseCardTypeFrom(&[
                CardTypeChoice::Creature,
                CardTypeChoice::Noncreature(NoncreatureCardType::Land),
            ]),
            Instruction::RevealTopToHandOthersToGraveyard {
                amount: 4,
                filter: LibrarySelectionFilter::ResolutionChosenCardType,
            },
        ],
    ),
    ..CardRules::EMPTY
};

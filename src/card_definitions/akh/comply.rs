pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseCardName { nonland: false },
            Instruction::ProhibitOpponentsCastingChosenNameUntilNextTurn,
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17567)),
        aftermath: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseCardName { nonland: false },
            Instruction::ProhibitOpponentsCastingChosenNameUntilNextTurn,
        ],
    ),
    extras: &CardExtras {
        aftermath: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

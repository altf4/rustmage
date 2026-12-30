pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::may(1),
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Jace, Arcane Strategist",
            )),
        ],
    ),
    ..CardRules::EMPTY
};

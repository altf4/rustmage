pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[
            Instruction::ReturnAllTargetsToHand,
            Instruction::SearchRequiredLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Jace, Ingenious Mind-Mage",
            )),
        ],
    ),
    ..CardRules::EMPTY
};

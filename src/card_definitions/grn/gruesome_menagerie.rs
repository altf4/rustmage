pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnGraveyardCreaturesOnePerManaValue(&[
            1, 2, 3,
        ])],
    ),
    ..CardRules::EMPTY
};

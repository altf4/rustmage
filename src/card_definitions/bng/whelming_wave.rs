pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnCreaturesWithoutSubtypes(&[
            "Kraken",
            "Leviathan",
            "Octopus",
            "Serpent",
        ])],
    ),
    ..CardRules::EMPTY
};

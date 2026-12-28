pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RemovePlayerCreatureKeywords {
                players: PlayerSet::Each,
                keywords: Keywords::INDESTRUCTIBLE,
            },
            Instruction::DamageCreaturesAndPlaneswalkersWithoutSubtype {
                subtype: "Bolas",
                amount: 5,
            },
        ],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                BattlefieldGroup::CREATURES,
                BattlefieldGroupEffect::RemoveKeywords(Keywords::INDESTRUCTIBLE),
            ),
            Instruction::DamageCreaturesAndPlaneswalkersWithoutSubtype {
                subtype: "Bolas",
                amount: 5,
            },
        ],
    ),
    ..CardRules::EMPTY
};

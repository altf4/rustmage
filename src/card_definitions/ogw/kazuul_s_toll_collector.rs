pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::ZERO),
            one(TargetRule::Filtered {
                base: &TargetRule::your_permanent(ARTIFACT_KIND),
                predicate: &TargetPredicate::Subtype("Equipment"),
            }),
            &[Instruction::AttachTargetEquipmentToSource],
        )
    }],
    ..CardRules::EMPTY
};

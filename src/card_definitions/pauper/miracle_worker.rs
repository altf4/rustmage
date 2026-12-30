pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Aura"),
            },
            predicate: &TargetPredicate::AuraOrEquipmentAttachedToControlledCreature,
        }),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        one(object(CREATURE_KIND | LAND_KIND | ARTIFACT_KIND)),
        &[Instruction::Tap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};

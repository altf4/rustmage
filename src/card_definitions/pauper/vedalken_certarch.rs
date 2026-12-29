pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
            3,
        ),
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(object(CREATURE_KIND | LAND_KIND | ARTIFACT_KIND)),
            &[Instruction::Tap(Subject::Targets)],
        )
    }],
    ..CardRules::EMPTY
};

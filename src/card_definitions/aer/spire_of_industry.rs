const COLORLESS: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        COLORLESS,
        ActivatedAbility {
            cost: ActivationCost {
                life: 1,
                ..COLORLESS.cost
            },
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            guard: ActivationGuard::at_least(
                StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
                1,
            ),
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};

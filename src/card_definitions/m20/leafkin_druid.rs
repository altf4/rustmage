pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::ChoiceStat {
            colors: 1 << ChoiceColor::Green.index(),
            amount: &StatValue::Sum(&[
                StatValue::Fixed(1),
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
                    minimum: 4,
                },
            ]),
        })],
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

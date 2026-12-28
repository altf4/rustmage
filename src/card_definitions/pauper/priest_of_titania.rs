pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::ChoiceStat {
            colors: 16,
            amount: &StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: -1,
                kind: 0,
                exclude: 0,
                subtype: Some("Elf"),
                basic: false,
                other: false,
                cards_only: false,
            }),
        })],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

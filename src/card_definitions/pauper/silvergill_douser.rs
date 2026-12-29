pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Stat(StatValue::CountUnion(&[
                CountFilter {
                    subtype: Some("Merfolk"),
                    ..CountFilter::controlled(0)
                },
                CountFilter {
                    subtype: Some("Faerie"),
                    ..CountFilter::controlled(0)
                },
            ])),
            power: -1,
            toughness: 0,
        }],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

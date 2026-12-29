const DESERT: CountFilter = CountFilter {
    subtype: Some("Desert"),
    ..CountFilter::controlled(0)
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::StatAtLeast {
            value: StatValue::CountUnion(&[
                DESERT,
                CountFilter {
                    zone: CountZone::Graveyard,
                    cards_only: true,
                    ..DESERT
                },
            ]),
            minimum: 1,
        },
        targets: one(TargetRule::Union(&[
            TargetRule::PLAYER,
            object(PLANESWALKER_KIND),
        ])),
        program: &[Instruction::damage(1)],
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

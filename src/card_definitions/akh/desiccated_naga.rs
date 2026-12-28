// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::StatAtLeast {
            value: StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: PLANESWALKER_KIND,
                exclude: 0,
                subtype: Some("Liliana"),
                basic: false,
                other: false,
                cards_only: false,
            }),
            minimum: 1,
        },
        cost: ActivationCost {
            generic: 3,
            colored: [0, 0, 1, 0, 0, 0],
            mana_component: true,

            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[
            Instruction::LoseLife(PlayerSet::Targeted, 2),
            Instruction::GainLife(PlayerSet::Controller, 2),
        ],
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

const GRAVE_CARD: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 0,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        sorcery: true,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            1,
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Grouped {
                    base: &GRAVE_CARD,
                    constraint: TargetGroupConstraint::SameGraveyard,
                },
                min: 0,
                max: 2,
            }),
            &[
                Instruction::ExileGraveTargets,
                Instruction::IfExiledCreature { skip: 1 },
                Instruction::GainLife(PlayerSet::Controller, 2),
            ],
        ),
        loyalty(
            -1,
            one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: true,
                tapped: false,
                min_mana: 0,
                max_mana: 1,
            }),
            &[Instruction::Exile],
        ),
        loyalty(
            -5,
            one(TargetRule::Player {
                opponent_only: false,
            }),
            &[
                Instruction::RememberCount(AmountValue::TargetPlayerStat {
                    group: 0,
                    value: StatValue::Count(CountFilter {
                        zone: CountZone::Exile,
                        relation: 0,
                        kind: 0,
                        exclude: 0,
                        subtype: None,
                        basic: false,
                        other: false,
                        cards_only: true,
                    }),
                }),
                Instruction::DamageScaled(AmountValue::MovedCount),
                Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::MovedCount),
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

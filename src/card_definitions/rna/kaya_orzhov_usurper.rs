const GRAVE_CARD: TargetRule = TargetRule::graveyard(0, TargetRelation::Any);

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
            TargetPlan::up_to(
                2,
                TargetRule::Grouped {
                    base: &GRAVE_CARD,
                    constraint: TargetGroupConstraint::SameGraveyard,
                },
            ),
            &[
                Instruction::ExileGraveTargets,
                Instruction::IfExiledCreature { skip: 1 },
                Instruction::gain_life(2),
            ],
        ),
        loyalty(
            -1,
            one(TargetRule::Object(ObjectTarget {
                nonland: true,
                max_mana: 1,
                ..ObjectTarget::ANY
            })),
            &[Instruction::Exile],
        ),
        loyalty(
            -5,
            one(TargetRule::PLAYER),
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
                Instruction::Damage(AmountValue::MovedCount),
                Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

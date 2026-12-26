const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::CreateEmblems {
                players: PlayerSet::Opponent,
                factory: Card::from_catalogue_id(10916),
            }],
        ),
        loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::DamageBattlefieldExceptSubtype {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                excluded_subtype: "Elemental",
                players: None,
                amount: 3,
            }],
        ),
        loyalty(
            0,
            one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1 | PLANESWALKER_KIND as u8,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::DamageScaled(AmountValue::ChosenX),
                Instruction::ExileDamagedIfDiesThisTurn,
            ],
        ),
    ],
    extras: &CardExtras {
        uncounterable: true,
        starting_loyalty: 6,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

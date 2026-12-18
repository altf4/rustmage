const fn loyalty(
    change: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(change),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::CreateTokens {
                token: Card(10351),
                amount: 1,
                tapped: false,
            }],
        ),
        loyalty(
            -3,
            one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: true,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            &[Instruction::ReturnToHandThenOwnerExilesCard],
        ),
        loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::CastOpponentFaceUpExileFree(3)],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

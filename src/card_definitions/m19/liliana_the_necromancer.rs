// Direct typed behavior from the paired Oracle and pinned XMage sources.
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
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(
            1,
            one(TargetRule::Player {
                opponent_only: false,
            }),
            &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Fixed(2),
            )],
        ),
        loyalty(
            -1,
            one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            &[Instruction::ReturnToHand],
        ),
        loyalty(
            -7,
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 2,
            }),
            &[
                Instruction::Destroy,
                Instruction::ChooseGraveyardReturnFromEitherUpTo(2),
            ],
        ),
    ],
    ..CardRules::EMPTY
};

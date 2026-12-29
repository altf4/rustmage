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
            one(TargetRule::PLAYER),
            &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Fixed(2),
            )],
        ),
        loyalty(
            -1,
            one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[Instruction::RETURN_TO_HAND],
        ),
        loyalty(
            -7,
            TargetPlan::up_to(2, TargetRule::CREATURE),
            &[
                Instruction::DESTROY,
                Instruction::ChooseGraveyardReturnFromEitherUpTo(2),
            ],
        ),
    ],
    ..CardRules::EMPTY
};

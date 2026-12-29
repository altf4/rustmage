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

const VICTIM: TargetSpec = TargetSpec::one(TargetRule::opposing_permanent(1 | 32));
const ANCHOR: TargetSpec = TargetSpec::one(TargetRule::your_permanent(32));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(4),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(32),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
            ))],
        ),
        loyalty(
            -3,
            TargetPlan::Groups(&[VICTIM, ANCHOR]),
            &[Instruction::ExileTargetUntilSecondTargetLeaves],
        ),
        loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::ReturnOwnedGraveyardPermanentsOfKinds(32)],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

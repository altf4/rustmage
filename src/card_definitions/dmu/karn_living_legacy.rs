pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            1,
            &[Instruction::create_tapped_tokens(
                Card::from_catalogue_id(6972),
                1,
            )],
        ),
        loyalty(
            -1,
            &[
                Instruction::MayPayGenericX {
                    maximum: None,
                    skip: 1,
                },
                Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                    LibraryLook::Amount(AmountValue::ResolutionManaPaid),
                    LibrarySelectionSpec {
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Any,
                        optional: false,
                        reveal: false,
                        remainder: LibraryRemainder::BottomRandom,
                    },
                )),
            ],
        ),
        loyalty(
            -7,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(6983))],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const fn loyalty(change: i32, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            loyalty: Some(change),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program,
        guard: ActivationGuard::Always,
        exhaust: false,
        cycling: false,
        sorcery: true,
        once_per_turn: false,
    }
}

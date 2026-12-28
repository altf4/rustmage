pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::Damage(5),
            Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(5),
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
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
        cost: ActivationCost {
            colored: [0, 0, 0, 2, 0, 0],
            mana_component: true,
            discard: true,
            alternatives: &[
                ManaCost {
                    generic: 0,
                    colored: [0, 1, 0, 1, 0, 0],
                },
                ManaCost {
                    generic: 0,
                    colored: [0, 2, 0, 0, 0, 0],
                },
            ],
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
    }],
    ..CardRules::EMPTY
};

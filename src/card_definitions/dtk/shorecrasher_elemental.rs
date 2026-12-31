pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(4, &[ChoiceColor::Blue]),
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },

    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::BLUE),
            &[Instruction::ExileBattlefieldSourceReturnToOwner(
                SourceReturnState::FaceDown,
            )],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)),
            &[
                Instruction::may(2),
                Instruction::grow(Subject::Source, 1, -1),
                Instruction::Skip(1),
                Instruction::grow(Subject::Source, -1, 1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};

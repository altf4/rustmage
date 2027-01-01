pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap(&[Instruction::ExileLibraryTopLinkedFaceDown {
            player: PlayerSet::Each,
            amount: 1,
        }]),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(7)).with_self_sacrifice(),
            &[
                Instruction::RevealLinkedExile,
                Instruction::ReturnLinkedExileToBattlefield,
            ],
        ),
    ],
    ..CardRules::EMPTY
};

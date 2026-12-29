pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue])),
            &[Instruction::grow(Subject::Source, 1, -1)],
        ),
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost::DISCARD),
                    exile_self: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2]))
                },
                &[Instruction::CreateEternalizedSourceCopy],
            )
        },
    ],
    ..CardRules::EMPTY
};

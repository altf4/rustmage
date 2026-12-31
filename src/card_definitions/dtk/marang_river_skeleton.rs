pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),

    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::BLACK),
        &[Instruction::Regenerate(Subject::Source)],
    )],
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(3, &[ChoiceColor::Black]),
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

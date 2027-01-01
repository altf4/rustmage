pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)),
        &[Instruction::Regenerate(Subject::Source)],
    )],
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::GREEN,
            megamorph: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

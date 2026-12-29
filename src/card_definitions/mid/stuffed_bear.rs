pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)),
        &[Instruction::AnimateSourceColored(
            AnimationSpec {
                artifact: true,
                creature_types: AnimationCreatureTypes::Named(&["Bear"]),
                base: Some((4, 4)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            },
            16,
        )],
    )],
    ..CardRules::EMPTY
};

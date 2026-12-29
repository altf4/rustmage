// Pinned Mutavault token; retains the land type during its temporary animation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(1)),
        &[Instruction::animate(
            Subject::Source,
            &AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::All,
                base: Some((2, 2)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            },
        )],
    )],
    deck_limit: None,
    ..CardRules::EMPTY
};

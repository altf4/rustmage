pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(
                SacrificeFilter::ARTIFACT_OR_CREATURE,
            )),
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::exile_and_play_through_next_turn(1)],
    )],
    ..CardRules::EMPTY
};

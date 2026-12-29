pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
            ..ActivationCost::TAP
        },
        &[Instruction::damage_players(PlayerSet::Opponent, 2)],
    )],
    ..CardRules::EMPTY
};

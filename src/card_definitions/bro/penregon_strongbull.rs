pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
            ..ActivationCost::mana(generic(1))
        },
        &[
            Instruction::grow(Subject::Source, 1, 1),
            Instruction::damage_players(PlayerSet::Opponent, 1),
        ],
    )],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(2),
                    filter: SacrificeFilter::ARTIFACT_OR_CREATURE,
                }),
                ..ActivationCost::ZERO
            },
            &[Instruction::damage_players(PlayerSet::Opponent, 1)],
        )
    }],
    ..CardRules::EMPTY
};

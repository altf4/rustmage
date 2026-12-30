// Complete printed obligations from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    kinds: CREATURE_KIND | ARTIFACT_KIND,
                    ..SacrificeFilter::OTHER_CREATURE
                })),
                ..ActivationCost::ZERO
            },
            &[Instruction::exile_and_play_through_next_turn(1)],
        )
    }],
    ..CardRules::EMPTY
};

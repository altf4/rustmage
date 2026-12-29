pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::search(SearchSpec::reveal_to_hand(SearchFilter::Artifact, 1)),
            Instruction::DiscardRandomRememberKinds(PlayerSet::Controller, 1),
            Instruction::IfDiscardedKinds {
                kinds: ARTIFACT_KIND,
                skip: 1,
            },
            Instruction::damage_players(PlayerSet::Opponent, 2),
        ],
    ),
    ..CardRules::EMPTY
};

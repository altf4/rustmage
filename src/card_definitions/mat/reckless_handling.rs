pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Search(SearchSpec {
                filter: SearchFilter::Artifact,
                maximum: 1,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: true,
            }),
            Instruction::DiscardRandomRememberKinds(PlayerSet::Controller, 1),
            Instruction::IfDiscardedKinds { kinds: 16, skip: 1 },
            Instruction::DamagePlayers(PlayerSet::Opponent, 2),
        ],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DestroyCreaturesWithoutKinds(0),
            Instruction::PreventKindsUntapInPlayersNextStep {
                players: PlayerSet::Controller,
                kinds: LAND_KIND,
            },
        ],
    ),
    ..CardRules::EMPTY
};

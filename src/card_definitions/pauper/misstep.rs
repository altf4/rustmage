pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::PreventKindsUntapInTargetPlayersNextStep(
            CREATURE_KIND,
        )],
    ),
    ..CardRules::EMPTY
};

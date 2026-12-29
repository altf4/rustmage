pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::PreventKindsUntapInTargetPlayersNextStep(1)],
    ),
    ..CardRules::EMPTY
};

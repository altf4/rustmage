pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::CopyTargetPlayersCreaturesWithExceptions(
            CopyExceptions::NONE,
        )],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::ShuffleGraveyardIntoLibrary(PlayerSet::Targeted),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};

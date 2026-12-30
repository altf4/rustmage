pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::ReturnTargetToHandRememberCopy,
            Instruction::may(1),
            Instruction::CopyReturnedTargetToControlledSubtypeUntilEndOfTurn("Shapeshifter"),
        ],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::ReturnTargetToHandRememberCopy,
            Instruction::May { skip: 1 },
            Instruction::CopyReturnedTargetToControlledSubtypeUntilEndOfTurn("Shapeshifter"),
        ],
    ),
    ..CardRules::EMPTY
};

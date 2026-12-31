pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::CreateCopyTokenFromTargetWithLki,
        ],
    ),
    ..CardRules::EMPTY
};

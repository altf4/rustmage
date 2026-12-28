pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::CreateTokenWhenTargetDiesThisTurn(Card::from_catalogue_id(15992)),
        ],
    ),
    ..CardRules::EMPTY
};

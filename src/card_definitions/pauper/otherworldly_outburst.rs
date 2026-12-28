pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 1,
                toughness: 0,
            },
            Instruction::CreateTokenWhenTargetDiesThisTurn(Card::from_catalogue_id(15992)),
        ],
    ),
    ..CardRules::EMPTY
};

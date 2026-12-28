pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: -1,
                toughness: -1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(6979), 1),
        ],
    ),
    ..CardRules::EMPTY
};

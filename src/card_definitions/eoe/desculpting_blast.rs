pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[
            Instruction::IfSubject {
                subject: Subject::Targets,
                filter: CreatureFilter {
                    attacking: true,
                    ..CreatureFilter::ANY
                },
                skip: 3,
            },
            Instruction::RETURN_TO_HAND,
            Instruction::create_tokens(Card(5537), 1),
            Instruction::Skip(1),
            Instruction::RETURN_TO_HAND,
        ],
    ),
    ..CardRules::EMPTY
};

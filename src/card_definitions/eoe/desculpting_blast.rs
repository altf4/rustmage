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
            Instruction::ReturnToHand,
            Instruction::create_tokens(Card(5537), 1),
            Instruction::Skip(1),
            Instruction::ReturnToHand,
        ],
    ),
    ..CardRules::EMPTY
};

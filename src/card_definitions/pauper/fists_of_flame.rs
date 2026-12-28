pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::draw(1),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                power: 1,
                toughness: 0,
                amount: AmountValue::Stat(StatValue::CardsDrawnThisTurn),
            },
        ],
    ),
    ..CardRules::EMPTY
};

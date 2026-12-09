pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 16)),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap,
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(6972),
                amount: 1,
                tapped: true,
            },
        ],
    ),
    ..CardRules::EMPTY
};

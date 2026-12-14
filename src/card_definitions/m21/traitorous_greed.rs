pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap,
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::AddMana(ManaProduction::Choice {
                mask: 0b1_1111,
                amount: 2,
            }),
        ],
    ),
    ..CardRules::EMPTY
};

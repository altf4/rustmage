// Direct typed behavior from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap(Subject::Targets),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::create_tokens(Card(5302), 1),
        ],
    ),
    ..CardRules::EMPTY
};

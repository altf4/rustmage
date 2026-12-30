pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(7)),
        &[
            Instruction::grow(Subject::Source, 2, 0),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::TRAMPLE,
            },
            Instruction::AttackWithoutDefenderThisTurn,
        ],
    )],
    ..CardRules::EMPTY
};

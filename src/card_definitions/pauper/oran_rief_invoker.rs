pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(8)),
        &[
            Instruction::grow(Subject::Source, 5, 5),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::TRAMPLE,
            },
        ],
    )],
    ..CardRules::EMPTY
};

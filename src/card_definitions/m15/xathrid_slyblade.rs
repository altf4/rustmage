pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::HEXPROOF,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black])),
        &[
            Instruction::RemoveKeywords {
                subject: Subject::Source,
                keywords: Keywords::HEXPROOF,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH),
            },
        ],
    )],
    ..CardRules::EMPTY
};

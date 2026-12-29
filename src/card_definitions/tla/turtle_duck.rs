pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(3)),
        &[
            Instruction::SetBaseStats {
                subject: Subject::Source,
                power: Some(4),
                toughness: None,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::TRAMPLE,
            },
        ],
    )],
    ..CardRules::EMPTY
};

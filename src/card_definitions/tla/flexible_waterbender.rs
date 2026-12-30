// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(3)),
        &[
            Instruction::WaterbendCost(3),
            Instruction::SetBaseStats {
                subject: Subject::Source,
                power: Some(5),
                toughness: Some(2),
            },
        ],
    )],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FIRST_STRIKE,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::BattlefieldAnyPlayer,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(2)),
            &[Instruction::RemoveKeywords {
                subject: Subject::Source,
                keywords: Keywords::FIRST_STRIKE,
            }],
        )
    }],
    ..CardRules::EMPTY
};

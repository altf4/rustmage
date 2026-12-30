pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::TRAMPLE,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::BattlefieldAnyPlayer,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(3)),
            &[Instruction::RemoveKeywords {
                subject: Subject::Source,
                keywords: Keywords::TRAMPLE,
            }],
        )
    }],
    ..CardRules::EMPTY
};

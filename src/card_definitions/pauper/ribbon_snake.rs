pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::BattlefieldAnyPlayer,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(2)),
            &[Instruction::RemoveKeywords {
                subject: Subject::Source,
                keywords: Keywords::FLYING,
            }],
        )
    }],
    ..CardRules::EMPTY
};

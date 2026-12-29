// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::HASTE,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
            &[Instruction::CreateCopyWithExceptionsAndDelayedSacrifice(
                CopyExceptions::BALLOON,
            )],
        )
    }],
    ..CardRules::EMPTY
};

// Direct complete Oracle program with private resolution-time library casting.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::untargeted(
            TriggerCondition::YouAttack,
            &[
                Instruction::CastLibraryTopUpToAttackingPower(6),
                Instruction::BottomLookedLibraryRandom,
            ],
        ),
    ],
    ..CardRules::EMPTY
};

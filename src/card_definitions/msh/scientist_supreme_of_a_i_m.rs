// Direct typed ability-copy behavior from full frozen Oracle and pinned Java.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        once_per_turn: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                life: 2,
                ..ActivationCost::ZERO
            },
            one(TargetRule::YourAbilityFromSourceKinds {
                kinds: ARTIFACT_KIND,
            }),
            &[Instruction::CopyTargetAbility { group: 0 }],
        )
    }],
    ..CardRules::EMPTY
};

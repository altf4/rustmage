pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrantControlledCreatureSelfAbilityUntilEndOfTurn(
                crate::engine::SelfGrantedAbilityKind::ProtectionFrom(
                    ProtectionQuality::NonHumanCreatures,
                ),
            ),
        ],
    ),
    ..CardRules::EMPTY
};

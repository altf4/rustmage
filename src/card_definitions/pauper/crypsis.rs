pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::GrantTargetSelfAbilityUntilEndOfTurn(
                crate::engine::SelfGrantedAbilityKind::ProtectionFrom(
                    ProtectionQuality::OpposingCreatures,
                ),
            ),
            Instruction::Untap(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};

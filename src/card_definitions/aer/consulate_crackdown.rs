pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ExileBattlefieldUntilSourceLeaves {
            filters: &[BattlefieldFilter {
                kinds: ARTIFACT_KIND,
                ..BattlefieldFilter::OPPONENTS
            }],
        },
    ])],
    ..CardRules::EMPTY
};

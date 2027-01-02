pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PERMANENT),
        &[
            Instruction::ChangeTargetTextUntilCleanup,
            Instruction::Cipher { ability: 0 },
        ],
    ),
    triggers: &[TriggeredAbility::CIPHER],
    ..CardRules::EMPTY
};

// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::TargetPlayerCreatureCount),
            Instruction::affect_group(
                &[BattlefieldFilter::CREATURE],
                BattlefieldGroupEffect::Destroy,
            ),
        ],
    ),
    ..CardRules::EMPTY
};

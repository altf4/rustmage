// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::PowerDamage {
            sources: &[0],
            recipients: CreaturePowerDamageRecipients::OtherCreaturesAndOpponents,
            factor: 1,
        }],
    ),
    ..CardRules::EMPTY
};

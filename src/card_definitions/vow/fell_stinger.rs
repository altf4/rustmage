pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::Exploit]),
        TriggeredAbility {
            condition: TriggerCondition::SelfExploits,
            targets: one(TargetRule::PLAYER),
            program: &[
                Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(2)),
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
            ],
        },
    ],
    ..CardRules::EMPTY
};

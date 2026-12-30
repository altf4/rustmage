// The hand look remains private; declining never forces the chosen player to draw.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::LIFELINK,
    triggers: &[
        TriggeredAbility::ward::<1>(),
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::LookTargetHandMayDiscardThenDraw],
        },
    ],
    ..CardRules::EMPTY
};

// Direct typed behavior; complete Oracle and pinned XMage reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreatureAttacksYou {
            colors: colors::WHITE,
        },
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};

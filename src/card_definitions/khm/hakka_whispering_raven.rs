pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ReturnSourceToHand(TargetZone::Battlefield),
            Instruction::scry(2),
        ],
    }],
    ..CardRules::EMPTY
};

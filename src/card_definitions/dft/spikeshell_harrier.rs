// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CreatureOrVehicle(CastRelation::Opponent)),
        program: &[
            Instruction::RETURN_TO_HAND,
            Instruction::DecreaseLeadingSpeed {
                players: PlayerSet::TargetController,
                minimum: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};

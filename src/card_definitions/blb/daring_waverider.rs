pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: 4 | 8,
            max_mana: 4,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        program: &[Instruction::CastTargetedGraveyardFree],
    }],
    ..CardRules::EMPTY
};

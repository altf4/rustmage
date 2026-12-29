pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
        program: &[Instruction::CastTargetedGraveyardFree],
    }],
    keywords: Keywords::DOUBLE_STRIKE,
    ..CardRules::EMPTY
};

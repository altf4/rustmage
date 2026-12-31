pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::in_your_graveyard(
            CREATURE_KIND | INSTANT_KIND | SORCERY_KIND,
        )),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileSelfCreatureDeath),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

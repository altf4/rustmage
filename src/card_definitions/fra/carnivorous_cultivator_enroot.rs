// Direct typed behavior from the pinned Oracle and XMage source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: one(TargetRule::in_your_graveyard(LAND_KIND)),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    extras: &CardExtras {
        enters_prepared: true,
        prepared_spell: Some(Card(5424)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

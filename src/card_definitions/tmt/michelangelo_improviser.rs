// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::PutHandCreatureAndLand],
    )],
    extras: &CardExtras {
        sneak_costs: &[ManaCost::with_symbols(2, &[ChoiceColor::Green; 2])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

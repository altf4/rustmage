// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::draw(1), Instruction::lose_life(1)],
    )],
    extras: &CardExtras {
        sneak_costs: &[ManaCost::with_symbols(1, &[ChoiceColor::Black])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

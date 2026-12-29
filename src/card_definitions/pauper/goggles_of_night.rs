pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::scry(1), Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::equip(generic(2))],

    ..CardRules::EMPTY
};

// Directly authored full frozen Oracle and pinned XMage body; shared rules are typed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::ControlledAbilityTargetsPlayerOrPermanent),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};

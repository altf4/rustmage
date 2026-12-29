// Directly authored from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ReturnDeath(ReturnDeathFilter::ControlledNontokenNonAngel),
        &[Instruction::ReturnDeathCard(ReturnKind::Angel)],
    )],
    ..CardRules::EMPTY
};

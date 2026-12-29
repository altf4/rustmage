// Directly authored from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ReturnDeath(ReturnDeathFilter::ControlledSubtype("Villain")),
        &[Instruction::ReturnDeathCard(ReturnKind::HeroFinality)],
    )],
    ..CardRules::EMPTY
};

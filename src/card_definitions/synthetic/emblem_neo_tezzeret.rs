pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledPermanentBecomesTapped {
            kinds: ARTIFACT_KIND,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};

const MERFOLK: Card = Card::from_catalogue_id(5576);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledPermanentsOfSubtypeTapped {
            subtype: "Merfolk",
            nontoken: true,
        },
        &[Instruction::create_tokens(MERFOLK, 1)],
    )],
    ..CardRules::EMPTY
};

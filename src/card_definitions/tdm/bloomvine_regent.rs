pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::SourceOr(&EntryPredicate::subtypes(&[
            "Dragon",
        ]))),
        &[Instruction::gain_life(3)],
    )],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Bloomvine Regent // Claim Territory"),
        omen_spell: Some(Card(5232)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

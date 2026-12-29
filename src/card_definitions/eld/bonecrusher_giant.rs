pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTargeted {
            relation: CastRelation::Any,
            spells_only: true,
        },
        &[Instruction::damage_players(
            PlayerSet::RelatedStackController,
            2,
        )],
    )],
    extras: &CardExtras {
        adventure_identity: Some("Bonecrusher Giant // Stomp"),
        adventure_spell: Some(Card(10476)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[Instruction::grow(Subject::Targets, 1, 0)],
    }],
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    extras: &CardExtras {
        adventure_identity: Some("Riling Dawnbreaker // Signaling Roar"),
        omen_spell: Some(Card(5225)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

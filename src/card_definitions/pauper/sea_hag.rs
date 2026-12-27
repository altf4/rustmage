pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrowCreatures {
            filter: CreatureFilter {
                relation: 1,
                other: false,
                subtype: None,
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            },
            power: -4,
            toughness: 0,
        }],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Sea Hag // Aquatic Ingress"),
        adventure_spell: Some(Card(16551)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

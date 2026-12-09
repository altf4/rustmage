pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastByController,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 12,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::ManaValueAtMostSourcePower,
        }),
        program: &[Instruction::ExileTargetCopyCastFree],
    }],
    extras: &CardExtras {
        prototype: Some(Card(6953)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

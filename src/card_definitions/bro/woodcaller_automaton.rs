pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastByController,
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 2,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[
            Instruction::Untap,
            Instruction::AnimateTargetsWithSourceStats(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Additional(&["Treefolk"]),
                base: None,
                keywords: Keywords::HASTE,
                duration: AnimationDuration::Permanent,
            }),
        ],
    }],
    extras: &CardExtras {
        prototype: Some(Card(6967)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

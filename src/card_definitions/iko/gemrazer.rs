pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MUTATE
        .union(Keywords::REACH)
        .union(Keywords::TRAMPLE),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[ManaCost {
                generic: 1,
                colored: [0, 0, 0, 0, 2, 0],
            }],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 16 | 32,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};

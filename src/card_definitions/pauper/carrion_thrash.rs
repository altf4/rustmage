pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: true,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 2,
                    colored: [0, 0, 0, 0, 0, 0],
                },
                skip: 1,
            },
            Instruction::ReturnToHand,
        ],
    }],
    ..CardRules::EMPTY
};

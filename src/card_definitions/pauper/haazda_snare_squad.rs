pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 0,
                    colored: [1, 0, 0, 0, 0, 0],
                },
                skip: 1,
            },
            Instruction::Tap,
        ],
    }],
    ..CardRules::EMPTY
};

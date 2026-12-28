pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 32,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[
            Instruction::May { skip: 1 },
            Instruction::ReturnTargets(ReturnSpec::OWNER),
        ],
    }],
    ..CardRules::EMPTY
};

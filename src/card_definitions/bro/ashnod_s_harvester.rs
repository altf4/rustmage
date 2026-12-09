pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[Instruction::Exile],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 1,
        colored: [0, 0, 1, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};

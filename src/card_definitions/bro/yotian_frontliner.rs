pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 0,
            other: true,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            power: 1,
            toughness: 1,
        }],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 0,
        colored: [1, 0, 0, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};

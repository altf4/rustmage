pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Historic,
            ordinal: None,
        },
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 1,
            tapped: false,
            other: false,
            nonland: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[Instruction::Tap],
    }],
    ..CardRules::EMPTY
};

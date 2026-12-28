pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Union(&[
            TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1 | 2 | 16 | 32 | 64,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: 3,
            },
            TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: 3,
                },
                predicate: &TargetPredicate::Kinds(BATTLE_KIND),
            },
        ])),
        program: &[Instruction::ReturnToHand],
    }],
    ..CardRules::EMPTY
};

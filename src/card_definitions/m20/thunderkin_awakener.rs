const ELEMENTAL: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Object {
        zone: TargetZone::Graveyard,
        kinds: 1,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    },
    predicate: &TargetPredicate::Subtype("Elemental"),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &ELEMENTAL,
            predicate: &TargetPredicate::ToughnessLessThanSourceToughness,
        }),
        program: &[Instruction::ReturnTargetTappedAttackingWithDelayedSacrifice],
    }],
    ..CardRules::EMPTY
};

const fn opposing(kinds: u8) -> TargetRule {
    TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds,
        relation: 1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &opposing(0),
                predicate: &TargetPredicate::Subtype("Human"),
            },
            opposing(16),
        ])),
        program: &[Instruction::GainControlWithoutAbilitiesOrCombatUntilSourceLeaves],
    }],
    ..CardRules::EMPTY
};

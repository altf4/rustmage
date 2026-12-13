const OWN_GRAVEYARD: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 0,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &OWN_GRAVEYARD,
                predicate: &TargetPredicate::Subtype("Elf"),
            },
            predicate: &TargetPredicate::OtherThanPhysicalSource,
        }),
        program: &[Instruction::ReturnToHand],
    }],
    ..CardRules::EMPTY
};

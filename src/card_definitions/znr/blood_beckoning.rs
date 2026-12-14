const CREATURE_CARD: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(CREATURE_CARD), &[Instruction::ReturnToHand]),
    extras: &CardExtras {
        kicker_cost: Some(generic(3)),
        kicked_targets: Some(TargetPlan::Single(TargetSpec {
            rule: CREATURE_CARD,
            min: 2,
            max: 2,
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

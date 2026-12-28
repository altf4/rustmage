const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 1,
        relation: 1,
        other: false,
        nonland: false,
        min_mana: 0,
        max_mana: u32::MAX,
        tapped: false,
    })),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: 1,
        bonus: BONUS,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureBecomesTapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],

    ..CardRules::EMPTY
};
